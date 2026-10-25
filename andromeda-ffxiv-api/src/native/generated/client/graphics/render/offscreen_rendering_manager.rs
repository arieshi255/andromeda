// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct OffscreenRenderingManager {
  pub __pad_0: [u8; 200],
  #[doc = "source-name: _cameras"]
  pub _cameras: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_render_camera; 8],
  #[doc = "source-name: _backgroundTextures"]
  pub _background_textures:
    [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 8],
  #[doc = "source-name: PrimitiveVSHandle"]
  pub primitive_vs_handle: *mut crate::native::client::system::resource::handle::ShaderPackageResourceHandle,
  #[doc = "source-name: PrimitivePSHandle"]
  pub primitive_ps_handle: *mut crate::native::client::system::resource::handle::ShaderPackageResourceHandle,
  #[doc = "source-name: PrimitiveVSPackage"]
  pub primitive_vs_package: *mut crate::native::client::graphics::kernel::ShaderPackage,
  #[doc = "source-name: PrimitivePSPackage"]
  pub primitive_ps_package: *mut crate::native::client::graphics::kernel::ShaderPackage,
  pub __tail: [u8; 40]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::render::OffscreenRenderingManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_8308708c87<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_8308708c878f>()?;
    __andromeda_prepared.revalidate(context)
  }
}