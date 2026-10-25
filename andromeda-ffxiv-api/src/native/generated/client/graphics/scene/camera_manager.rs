// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CameraManager {
  pub __pad_0: [u8; 80],
  #[doc = "source-name: CameraIndex"]
  pub camera_index: i32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: _cameras"]
  pub _cameras: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_scene_camera; 14],
  pub __pad_2: [u8; 24],
  #[doc = "source-name: OffscreenCamera"]
  pub offscreen_camera: *mut crate::native::client::graphics::scene::OffscreenCamera,
  pub __tail: [u8; 72]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::CameraManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_00d450d7f6<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_00d450d7f64c>()?;
    __andromeda_prepared.revalidate(context)
  }
}