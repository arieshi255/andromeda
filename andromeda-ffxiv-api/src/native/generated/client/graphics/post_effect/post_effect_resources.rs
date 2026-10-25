// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PostEffectResources {
  pub __pad_0: [u8; 16],
  #[doc = "source-name: _vertexShaders"]
  pub _vertex_shaders:
    [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_shadercoderesourcehandle;
      16],
  #[doc = "source-name: VertexDeclaration"]
  pub vertex_declaration: *mut core::ffi::c_void,
  #[doc = "source-name: VertexBuffer"]
  pub vertex_buffer: *mut core::ffi::c_void,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: ParamBuffer"]
  pub param_buffer: *mut crate::native::client::graphics::kernel::ConstantBuffer,
  pub __pad_2: [u8; 8],
  #[doc = "source-name: SamplingOffsetBuffer"]
  pub sampling_offset_buffer: *mut crate::native::client::graphics::kernel::ConstantBuffer,
  pub __pad_3: [u8; 8],
  #[doc = "source-name: DynamicViewportResolutionBuffer"]
  pub dynamic_viewport_resolution_buffer: *mut crate::native::client::graphics::kernel::ConstantBuffer
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::post_effect::PostEffectResources {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_4132fa1138<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_4132fa113851>()?;
    __andromeda_prepared.revalidate(context)
  }
}