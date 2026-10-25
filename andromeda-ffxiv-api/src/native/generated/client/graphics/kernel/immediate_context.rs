// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ImmediateContext {
  pub __storage: [u8; 6232]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ImmediateContext {
  #[doc = "source-name: BackBufferReference"]
  pub const BACK_BUFFER_REFERENCE_OFFSET: usize = 40;
  #[doc = "source-name: BackBufferReference"]
  pub unsafe fn back_buffer_reference(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BACK_BUFFER_REFERENCE_OFFSET).cast())
  }
  #[doc = "source-name: BackBufferReference"]
  pub unsafe fn set_back_buffer_reference(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::BACK_BUFFER_REFERENCE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ImmediateContext {
  #[doc = "source-name: BlendStateFlag"]
  pub const BLEND_STATE_FLAG_OFFSET: usize = 6067;
  #[doc = "source-name: BlendStateFlag"]
  pub unsafe fn blend_state_flag(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BLEND_STATE_FLAG_OFFSET).cast())
  }
  #[doc = "source-name: BlendStateFlag"]
  pub unsafe fn set_blend_state_flag(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BLEND_STATE_FLAG_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ImmediateContext {
  #[doc = "source-name: CopyPixelShader"]
  pub const COPY_PIXEL_SHADER_OFFSET: usize = 6160;
  #[doc = "source-name: CopyPixelShader"]
  pub unsafe fn copy_pixel_shader(&self) -> *mut crate::native::client::graphics::kernel::PixelShader {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COPY_PIXEL_SHADER_OFFSET).cast())
  }
  #[doc = "source-name: CopyPixelShader"]
  pub unsafe fn set_copy_pixel_shader(&mut self, value: *mut crate::native::client::graphics::kernel::PixelShader) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COPY_PIXEL_SHADER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ImmediateContext {
  #[doc = "source-name: CopyValidColorPixelShader"]
  pub const COPY_VALID_COLOR_PIXEL_SHADER_OFFSET: usize = 6168;
  #[doc = "source-name: CopyValidColorPixelShader"]
  pub unsafe fn copy_valid_color_pixel_shader(&self) -> *mut crate::native::client::graphics::kernel::PixelShader {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::COPY_VALID_COLOR_PIXEL_SHADER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CopyValidColorPixelShader"]
  pub unsafe fn set_copy_valid_color_pixel_shader(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::PixelShader
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::COPY_VALID_COLOR_PIXEL_SHADER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ImmediateContext {
  #[doc = "source-name: CopyVertexShader"]
  pub const COPY_VERTEX_SHADER_OFFSET: usize = 6152;
  #[doc = "source-name: CopyVertexShader"]
  pub unsafe fn copy_vertex_shader(&self) -> *mut crate::native::client::graphics::kernel::VertexShader {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COPY_VERTEX_SHADER_OFFSET).cast())
  }
  #[doc = "source-name: CopyVertexShader"]
  pub unsafe fn set_copy_vertex_shader(&mut self, value: *mut crate::native::client::graphics::kernel::VertexShader) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COPY_VERTEX_SHADER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ImmediateContext {
  #[doc = "source-name: CurrentBlendState"]
  pub const CURRENT_BLEND_STATE_OFFSET: usize = 6068;
  #[doc = "source-name: CurrentBlendState"]
  pub unsafe fn current_blend_state(&self) -> crate::native::client::graphics::kernel::PackedBlendStateDesc {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_BLEND_STATE_OFFSET).cast())
  }
  #[doc = "source-name: CurrentBlendState"]
  pub unsafe fn set_current_blend_state(
    &mut self,
    value: crate::native::client::graphics::kernel::PackedBlendStateDesc
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_BLEND_STATE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ImmediateContext {
  #[doc = "source-name: CurrentDepthState"]
  pub const CURRENT_DEPTH_STATE_OFFSET: usize = 172;
  #[doc = "source-name: CurrentDepthState"]
  pub unsafe fn current_depth_state(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_DEPTH_STATE_OFFSET).cast())
  }
  #[doc = "source-name: CurrentDepthState"]
  pub unsafe fn set_current_depth_state(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_DEPTH_STATE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ImmediateContext {
  #[doc = "source-name: CurrentDepthStencilBuffer"]
  pub const CURRENT_DEPTH_STENCIL_BUFFER_OFFSET: usize = 80;
  #[doc = "source-name: CurrentDepthStencilBuffer"]
  pub unsafe fn current_depth_stencil_buffer(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURRENT_DEPTH_STENCIL_BUFFER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurrentDepthStencilBuffer"]
  pub unsafe fn set_current_depth_stencil_buffer(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::Texture
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_DEPTH_STENCIL_BUFFER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ImmediateContext {
  #[doc = "source-name: CurrentDomainShader"]
  pub const CURRENT_DOMAIN_SHADER_OFFSET: usize = 3856;
  #[doc = "source-name: CurrentDomainShader"]
  pub unsafe fn current_domain_shader(&self) -> *mut crate::native::client::graphics::kernel::DomainShader {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_DOMAIN_SHADER_OFFSET).cast())
  }
  #[doc = "source-name: CurrentDomainShader"]
  pub unsafe fn set_current_domain_shader(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::DomainShader
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_DOMAIN_SHADER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ImmediateContext {
  #[doc = "source-name: CurrentGeometryShader"]
  pub const CURRENT_GEOMETRY_SHADER_OFFSET: usize = 1840;
  #[doc = "source-name: CurrentGeometryShader"]
  pub unsafe fn current_geometry_shader(&self) -> *mut crate::native::client::graphics::kernel::GeometryShader {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_GEOMETRY_SHADER_OFFSET).cast())
  }
  #[doc = "source-name: CurrentGeometryShader"]
  pub unsafe fn set_current_geometry_shader(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::GeometryShader
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_GEOMETRY_SHADER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ImmediateContext {
  #[doc = "source-name: CurrentHullShader"]
  pub const CURRENT_HULL_SHADER_OFFSET: usize = 2848;
  #[doc = "source-name: CurrentHullShader"]
  pub unsafe fn current_hull_shader(&self) -> *mut crate::native::client::graphics::kernel::HullShader {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_HULL_SHADER_OFFSET).cast())
  }
  #[doc = "source-name: CurrentHullShader"]
  pub unsafe fn set_current_hull_shader(&mut self, value: *mut crate::native::client::graphics::kernel::HullShader) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_HULL_SHADER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ImmediateContext {
  #[doc = "source-name: CurrentPixelShader"]
  pub const CURRENT_PIXEL_SHADER_OFFSET: usize = 440;
  #[doc = "source-name: CurrentPixelShader"]
  pub unsafe fn current_pixel_shader(&self) -> *mut crate::native::client::graphics::kernel::PixelShader {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_PIXEL_SHADER_OFFSET).cast())
  }
  #[doc = "source-name: CurrentPixelShader"]
  pub unsafe fn set_current_pixel_shader(&mut self, value: *mut crate::native::client::graphics::kernel::PixelShader) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_PIXEL_SHADER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ImmediateContext {
  #[doc = "source-name: CurrentPrimitiveTopology"]
  pub const CURRENT_PRIMITIVE_TOPOLOGY_OFFSET: usize = 6104;
  #[doc = "source-name: CurrentPrimitiveTopology"]
  pub unsafe fn current_primitive_topology(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURRENT_PRIMITIVE_TOPOLOGY_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurrentPrimitiveTopology"]
  pub unsafe fn set_current_primitive_topology(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_PRIMITIVE_TOPOLOGY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ImmediateContext {
  #[doc = "source-name: CurrentScissorRect"]
  pub const CURRENT_SCISSOR_RECT_OFFSET: usize = 8;
  #[doc = "source-name: CurrentScissorRect"]
  pub unsafe fn current_scissor_rect(&self) -> crate::native::common::math::Rectangle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_SCISSOR_RECT_OFFSET).cast())
  }
  #[doc = "source-name: CurrentScissorRect"]
  pub unsafe fn set_current_scissor_rect(&mut self, value: crate::native::common::math::Rectangle) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_SCISSOR_RECT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ImmediateContext {
  #[doc = "source-name: CurrentStencilState"]
  pub const CURRENT_STENCIL_STATE_OFFSET: usize = 176;
  #[doc = "source-name: CurrentStencilState"]
  pub unsafe fn current_stencil_state(&self) -> crate::native::client::graphics::kernel::PackedDepthStencilDesc {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_STENCIL_STATE_OFFSET).cast())
  }
  #[doc = "source-name: CurrentStencilState"]
  pub unsafe fn set_current_stencil_state(
    &mut self,
    value: crate::native::client::graphics::kernel::PackedDepthStencilDesc
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_STENCIL_STATE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ImmediateContext {
  #[doc = "source-name: CurrentVertexShader"]
  pub const CURRENT_VERTEX_SHADER_OFFSET: usize = 208;
  #[doc = "source-name: CurrentVertexShader"]
  pub unsafe fn current_vertex_shader(&self) -> *mut crate::native::client::graphics::kernel::VertexShader {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_VERTEX_SHADER_OFFSET).cast())
  }
  #[doc = "source-name: CurrentVertexShader"]
  pub unsafe fn set_current_vertex_shader(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::VertexShader
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_VERTEX_SHADER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ImmediateContext {
  #[doc = "source-name: D3D11DeviceContext"]
  pub const D3D11_DEVICE_CONTEXT_OFFSET: usize = 3048;
  #[doc = "source-name: D3D11DeviceContext"]
  pub unsafe fn d3d11_device_context(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::D3D11_DEVICE_CONTEXT_OFFSET).cast())
  }
  #[doc = "source-name: D3D11DeviceContext"]
  pub unsafe fn set_d3d11_device_context(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::D3D11_DEVICE_CONTEXT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ImmediateContext {
  #[doc = "source-name: D3D11DeviceContext_2"]
  pub const D3D11_DEVICE_CONTEXT_2_OFFSET: usize = 6072;
  #[doc = "source-name: D3D11DeviceContext_2"]
  pub unsafe fn d3d11_device_context_2(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::D3D11_DEVICE_CONTEXT_2_OFFSET).cast())
  }
  #[doc = "source-name: D3D11DeviceContext_2"]
  pub unsafe fn set_d3d11_device_context_2(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::D3D11_DEVICE_CONTEXT_2_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ImmediateContext {
  #[doc = "source-name: DepthCopyPixelShader"]
  pub const DEPTH_COPY_PIXEL_SHADER_OFFSET: usize = 6184;
  #[doc = "source-name: DepthCopyPixelShader"]
  pub unsafe fn depth_copy_pixel_shader(&self) -> *mut crate::native::client::graphics::kernel::PixelShader {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEPTH_COPY_PIXEL_SHADER_OFFSET).cast())
  }
  #[doc = "source-name: DepthCopyPixelShader"]
  pub unsafe fn set_depth_copy_pixel_shader(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::PixelShader
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DEPTH_COPY_PIXEL_SHADER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ImmediateContext {
  #[doc = "source-name: DepthCopyVertexShader"]
  pub const DEPTH_COPY_VERTEX_SHADER_OFFSET: usize = 6176;
  #[doc = "source-name: DepthCopyVertexShader"]
  pub unsafe fn depth_copy_vertex_shader(&self) -> *mut crate::native::client::graphics::kernel::VertexShader {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DEPTH_COPY_VERTEX_SHADER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DepthCopyVertexShader"]
  pub unsafe fn set_depth_copy_vertex_shader(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::VertexShader
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DEPTH_COPY_VERTEX_SHADER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ImmediateContext {
  #[doc = "source-name: ManualClearQuadPixelShader"]
  pub const MANUAL_CLEAR_QUAD_PIXEL_SHADER_OFFSET: usize = 1800;
  #[doc = "source-name: ManualClearQuadPixelShader"]
  pub unsafe fn manual_clear_quad_pixel_shader(&self) -> *mut crate::native::client::graphics::kernel::PixelShader {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MANUAL_CLEAR_QUAD_PIXEL_SHADER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ManualClearQuadPixelShader"]
  pub unsafe fn set_manual_clear_quad_pixel_shader(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::PixelShader
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MANUAL_CLEAR_QUAD_PIXEL_SHADER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ImmediateContext {
  #[doc = "source-name: ManualClearQuadVertexShader"]
  pub const MANUAL_CLEAR_QUAD_VERTEX_SHADER_OFFSET: usize = 1792;
  #[doc = "source-name: ManualClearQuadVertexShader"]
  pub unsafe fn manual_clear_quad_vertex_shader(&self) -> *mut crate::native::client::graphics::kernel::VertexShader {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MANUAL_CLEAR_QUAD_VERTEX_SHADER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ManualClearQuadVertexShader"]
  pub unsafe fn set_manual_clear_quad_vertex_shader(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::VertexShader
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MANUAL_CLEAR_QUAD_VERTEX_SHADER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ImmediateContext {
  #[doc = "source-name: _currentRenderTargets"]
  pub const _CURRENT_RENDER_TARGETS_OFFSET: usize = 40;
  #[doc = "source-name: _currentRenderTargets"]
  pub unsafe fn _current_render_targets(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_CURRENT_RENDER_TARGETS_OFFSET).cast())
  }
  #[doc = "source-name: _currentRenderTargets"]
  pub unsafe fn set__current_render_targets(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 5]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_CURRENT_RENDER_TARGETS_OFFSET)
        .cast(),
      value
    );
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::ImmediateContext {
  /// source-name: DoClearCommand
  /// Generated native callable for DoClearCommand.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn do_clear_command_c0d28ce4cc<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    clear_command: *mut crate::native::client::graphics::kernel::RenderCommandClear
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c0d28ce4cc05>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::graphics::kernel::RenderCommandClear
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, clear_command) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::ImmediateContext {
  /// source-name: DoClearCommandViaDraw
  /// Generated native callable for DoClearCommandViaDraw.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn do_clear_command_via_draw_691c4bf8fd<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    clear_command: *mut crate::native::client::graphics::kernel::RenderCommandClear
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_691c4bf8fd34>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::graphics::kernel::RenderCommandClear
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, clear_command) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::ImmediateContext {
  /// source-name: DoSetTargetCommand
  /// Generated native callable for DoSetTargetCommand.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn do_set_target_command_eb54365098<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    command: *mut crate::native::client::graphics::kernel::RenderCommandSetTarget
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_eb54365098b0>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::graphics::kernel::RenderCommandSetTarget
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, command) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::ImmediateContext {
  /// source-name: ExecuteCommands
  /// Generated native callable for ExecuteCommands.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn execute_commands_da8ead6eb5<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    render_command_count: u32,
    a3: *mut u32,
    render_commands: *mut crate::native::client::graphics::kernel::RenderCommandBufferGroup
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_da8ead6eb506>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        *mut u32,
        *mut crate::native::client::graphics::kernel::RenderCommandBufferGroup
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, render_command_count, a3, render_commands) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::ImmediateContext {
  /// source-name: PreprocessCommands
  /// Generated native callable for PreprocessCommands.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn preprocess_commands_a0180a64b7<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    render_commands: *mut crate::native::client::graphics::kernel::RenderCommandBufferGroup,
    render_command_count: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a0180a64b782>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::graphics::kernel::RenderCommandBufferGroup,
        u32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, render_commands, render_command_count) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::ImmediateContext {
  /// source-name: ProcessCommands
  /// Generated native callable for ProcessCommands.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn process_commands_c8f6fe0282<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    render_commands: *mut crate::native::client::graphics::kernel::RenderCommandBufferGroup,
    render_command_count: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c8f6fe02822b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::graphics::kernel::RenderCommandBufferGroup,
        u32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, render_commands, render_command_count) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::ImmediateContext {
  /// source-name: SetDefaultState
  /// Generated native callable for SetDefaultState.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_default_state_6e53c45dbe<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6e53c45dbe0f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::ImmediateContext {
  /// source-name: SetMultiViewports
  /// Generated native callable for SetMultiViewports.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_multi_viewports_aec1c51f34<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    viewport_count: u32,
    viewports: *mut crate::native::common::math::IntRectangle,
    min_depths: *mut f32,
    max_depths: *mut f32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_aec1c51f34c9>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        *mut crate::native::common::math::IntRectangle,
        *mut f32,
        *mut f32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(__andromeda_receiver, viewport_count, viewports, min_depths, max_depths)
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::ImmediateContext {
  /// source-name: SetPixelShader
  /// Generated native callable for SetPixelShader.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_pixel_shader_481d77a0b4<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    pixel_shader: *mut crate::native::client::graphics::kernel::PixelShader,
    constant_buffers: *mut *mut core::ffi::c_void
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_481d77a0b428>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::graphics::kernel::PixelShader,
        *mut *mut core::ffi::c_void
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, pixel_shader, constant_buffers) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::ImmediateContext {
  /// source-name: SetVertexShader
  /// Generated native callable for SetVertexShader.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_vertex_shader_ee4ebc54b6<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    vertex_shader: *mut crate::native::client::graphics::kernel::VertexShader,
    constant_buffers: *mut *mut core::ffi::c_void
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ee4ebc54b672>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::graphics::kernel::VertexShader,
        *mut *mut core::ffi::c_void
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, vertex_shader, constant_buffers) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::ImmediateContext {
  /// source-name: SetViewport
  /// Generated native callable for SetViewport.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_viewport_0c84f0f2ad<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    viewport_rectangle: *mut crate::native::common::math::IntRectangle,
    min_depth: f32,
    max_depth: f32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0c84f0f2ad2f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::common::math::IntRectangle,
        f32,
        f32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, viewport_rectangle, min_depth, max_depth) });
    }
  }
}