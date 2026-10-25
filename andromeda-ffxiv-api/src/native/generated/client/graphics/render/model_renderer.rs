// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ModelRenderer {
  #[doc = "source-name: BaseRenderer"]
  pub base_renderer: crate::native::client::graphics::render::BaseRenderer,
  #[doc = "source-name: _constantSamplerIds"]
  pub _constant_sampler_ids: [u32; 23],
  pub __pad_0: [u8; 4],
  #[doc = "source-name: _sceneKeys"]
  pub _scene_keys: [crate::native::client::graphics::kernel::ShaderSceneKey; 20],
  #[doc = "source-name: _subViewKeys"]
  pub _sub_view_keys: [crate::native::client::graphics::kernel::ShaderSubViewKey; 5],
  #[doc = "source-name: CharacterSelectionModelVS"]
  pub character_selection_model_vs: *mut crate::native::client::system::resource::handle::ShaderCodeResourceHandle,
  #[doc = "source-name: CharacterSelectionModelPS"]
  pub character_selection_model_ps: *mut crate::native::client::system::resource::handle::ShaderCodeResourceHandle,
  #[doc = "source-name: DitherTexture"]
  pub dither_texture: *mut crate::native::client::system::resource::handle::TextureResourceHandle,
  #[doc = "source-name: IrisShaderPackage"]
  pub iris_shader_package: *mut crate::native::client::system::resource::handle::ShaderPackageResourceHandle,
  #[doc = "source-name: CharacterGlassShaderPackage"]
  pub character_glass_shader_package: *mut crate::native::client::system::resource::handle::ShaderPackageResourceHandle,
  #[doc = "source-name: CharacterTransparencyShaderPackage"]
  pub character_transparency_shader_package:
    *mut crate::native::client::system::resource::handle::ShaderPackageResourceHandle,
  #[doc = "source-name: CharacterTattooShaderPackage"]
  pub character_tattoo_shader_package:
    *mut crate::native::client::system::resource::handle::ShaderPackageResourceHandle,
  #[doc = "source-name: CharacterOcclusionShaderPackage"]
  pub character_occlusion_shader_package:
    *mut crate::native::client::system::resource::handle::ShaderPackageResourceHandle,
  pub __pad_1: [u8; 280],
  #[doc = "source-name: SkiningConnectionVertexCS"]
  pub skining_connection_vertex_cs: *mut crate::native::client::system::resource::handle::ShaderCodeResourceHandle,
  pub __pad_2: [u8; 48],
  #[doc = "source-name: JobSystem"]
  pub job_system: crate::native::client::graphics::JobSystem
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::render::ModelRenderer {
  /// source-name: OnRenderMaterial
  /// Generated native callable for OnRenderMaterial.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn on_render_material_2913f06f02<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    param: *mut crate::native::client::graphics::render::model_renderer_members::OnRenderMaterialParams2,
    material: *mut crate::native::client::graphics::render::Material,
    material_index: u32
  ) -> Result<*mut u16, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2913f06f02ab>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::graphics::render::model_renderer_members::OnRenderMaterialParams2,
        *mut crate::native::client::graphics::render::Material,
        u32
      ) -> *mut u16 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, param, material, material_index) });
    }
  }
}