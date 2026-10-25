use core::mem::{align_of, size_of};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::RenderCommandClear>() == 56);
  assert!(align_of::<crate::native::client::graphics::kernel::RenderCommandClear>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::RenderCommandClear,
      render_command
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::RenderCommandClear, clear_flags) == 4);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::RenderCommandClear, color_r) == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::RenderCommandClear, color_g) == 12);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::RenderCommandClear, color_b) == 16);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::RenderCommandClear, color_a) == 20);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::RenderCommandClear, clear_depth) == 24);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::RenderCommandClear,
      clear_stencil
    ) == 28
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::RenderCommandClear,
      stencil_reference
    ) == 29
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::RenderCommandClear,
      clear_rectangle_ptr
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::RenderCommandClear,
      clear_rectangle
    ) == 40
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::RenderCommandClearDepth>() == 64);
  assert!(align_of::<crate::native::client::graphics::kernel::RenderCommandClearDepth>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::RenderCommandClearDepth,
      switch_type
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::RenderCommandClearDepth,
      clear_type
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::RenderCommandClearDepth,
      color_b
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::RenderCommandClearDepth,
      color_g
    ) == 12
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::RenderCommandClearDepth,
      color_r
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::RenderCommandClearDepth,
      color_a
    ) == 20
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::RenderCommandClearDepth,
      clear_depth
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::RenderCommandClearDepth,
      clear_stencil
    ) == 28
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::RenderCommandClearDepth,
      clear_check
    ) == 32
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::RenderCommandClearDepth, top) == 36);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::RenderCommandClearDepth, left) == 40);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::RenderCommandClearDepth, width) == 44);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::RenderCommandClearDepth, height) == 48);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::RenderCommandClearDepth, min_z) == 52);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::RenderCommandClearDepth, max_z) == 56);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::RenderCommandExecuteSubCommandList>() == 8);
  assert!(align_of::<crate::native::client::graphics::kernel::RenderCommandExecuteSubCommandList>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::RenderCommandExecuteSubCommandList,
      render_command
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::RenderCommandExecuteSubCommandList,
      list_index
    ) == 4
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::RenderCommandMultiViewport>() == 128);
  assert!(align_of::<crate::native::client::graphics::kernel::RenderCommandMultiViewport>() == 4);
  assert!(crate::native::client::graphics::kernel::RenderCommandMultiViewport::RENDER_COMMAND_OFFSET == 0);
  assert!(crate::native::client::graphics::kernel::RenderCommandMultiViewport::SWITCH_TYPE_OFFSET == 0);
  assert!(crate::native::client::graphics::kernel::RenderCommandMultiViewport::_VIEWPORT_RECTS_OFFSET == 4);
  assert!(crate::native::client::graphics::kernel::RenderCommandMultiViewport::_MIN_DEPTHS_OFFSET == 84);
  assert!(crate::native::client::graphics::kernel::RenderCommandMultiViewport::_MAX_DEPTHS_OFFSET == 104);
  assert!(crate::native::client::graphics::kernel::RenderCommandMultiViewport::VIEWPORT_COUNT_OFFSET == 124);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::RenderCommandQuery>() == 24);
  assert!(align_of::<crate::native::client::graphics::kernel::RenderCommandQuery>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::RenderCommandQuery,
      render_command
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::RenderCommandQuery, query) == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::RenderCommandQuery, action) == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::RenderCommandScissorsRect>() == 32);
  assert!(align_of::<crate::native::client::graphics::kernel::RenderCommandScissorsRect>() == 4);
  assert!(crate::native::client::graphics::kernel::RenderCommandScissorsRect::RENDER_COMMAND_OFFSET == 0);
  assert!(crate::native::client::graphics::kernel::RenderCommandScissorsRect::SWITCH_TYPE_OFFSET == 0);
  assert!(crate::native::client::graphics::kernel::RenderCommandScissorsRect::LEFT_OFFSET == 4);
  assert!(crate::native::client::graphics::kernel::RenderCommandScissorsRect::SCISSOR_RECT_OFFSET == 4);
  assert!(crate::native::client::graphics::kernel::RenderCommandScissorsRect::TOP_OFFSET == 8);
  assert!(crate::native::client::graphics::kernel::RenderCommandScissorsRect::RIGHT_OFFSET == 12);
  assert!(crate::native::client::graphics::kernel::RenderCommandScissorsRect::BOTTOM_OFFSET == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::RenderCommandSetSaveTextureFilePath>() == 16);
  assert!(align_of::<crate::native::client::graphics::kernel::RenderCommandSetSaveTextureFilePath>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::RenderCommandSetSaveTextureFilePath,
      render_command
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::RenderCommandSetSaveTextureFilePath,
      file_path
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::RenderCommandSetTarget>() == 64);
  assert!(align_of::<crate::native::client::graphics::kernel::RenderCommandSetTarget>() == 8);
  assert!(crate::native::client::graphics::kernel::RenderCommandSetTarget::RENDER_COMMAND_OFFSET == 0);
  assert!(crate::native::client::graphics::kernel::RenderCommandSetTarget::SWITCH_TYPE_OFFSET == 0);
  assert!(crate::native::client::graphics::kernel::RenderCommandSetTarget::RENDER_TARGET_COUNT_OFFSET == 4);
  assert!(crate::native::client::graphics::kernel::RenderCommandSetTarget::_RENDER_TARGETS_OFFSET == 8);
  assert!(crate::native::client::graphics::kernel::RenderCommandSetTarget::DEPTH_BUFFER_OFFSET == 48);
  assert!(crate::native::client::graphics::kernel::RenderCommandSetTarget::UNK0_OFFSET == 56);
  assert!(crate::native::client::graphics::kernel::RenderCommandSetTarget::UNK1_OFFSET == 60);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::RenderCommandViewport>() == 32);
  assert!(align_of::<crate::native::client::graphics::kernel::RenderCommandViewport>() == 4);
  assert!(crate::native::client::graphics::kernel::RenderCommandViewport::RENDER_COMMAND_OFFSET == 0);
  assert!(crate::native::client::graphics::kernel::RenderCommandViewport::SWITCH_TYPE_OFFSET == 0);
  assert!(crate::native::client::graphics::kernel::RenderCommandViewport::TOP_LEFT_Y_OFFSET == 4);
  assert!(crate::native::client::graphics::kernel::RenderCommandViewport::VIEWPORT_RECT_OFFSET == 4);
  assert!(crate::native::client::graphics::kernel::RenderCommandViewport::TOP_LEFT_X_OFFSET == 8);
  assert!(crate::native::client::graphics::kernel::RenderCommandViewport::BOTTOM_RIGHT_Y_OFFSET == 12);
  assert!(crate::native::client::graphics::kernel::RenderCommandViewport::BOTTOM_RIGHT_X_OFFSET == 16);
  assert!(crate::native::client::graphics::kernel::RenderCommandViewport::MIN_DEPTH_OFFSET == 20);
  assert!(crate::native::client::graphics::kernel::RenderCommandViewport::MAX_DEPTH_OFFSET == 24);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::Shader>() == 32);
  assert!(align_of::<crate::native::client::graphics::kernel::Shader>() == 8);
  assert!(crate::native::client::graphics::kernel::Shader::REFERENCED_CLASS_BASE_OFFSET == 0);
  assert!(crate::native::client::graphics::kernel::Shader::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::ShaderNode>() == 56);
  assert!(align_of::<crate::native::client::graphics::kernel::ShaderNode>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::ShaderNode, owner_package) == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::ShaderNode, pass_num) == 16);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::ShaderNode, _pass_indices) == 20);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::ShaderNode, passes) == 40);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::ShaderNode, shader_keys) == 48);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::ShaderPackage>() == 376);
  assert!(align_of::<crate::native::client::graphics::kernel::ShaderPackage>() == 8);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::REFERENCED_CLASS_BASE_OFFSET == 0);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::VERTEX_SHADERS_OFFSET == 16);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::PIXEL_SHADERS_OFFSET == 48);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::HULL_SHADERS_OFFSET == 80);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::DOMAIN_SHADERS_OFFSET == 112);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::GEOMETRY_SHADERS_OFFSET == 144);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::SHADER_NODES_OFFSET == 176);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::MATERIAL_CONSTANT_BUFFER_SIZE_OFFSET == 208);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::MATERIAL_ELEMENT_COUNT_OFFSET == 212);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::CONSTANT_COUNT_OFFSET == 216);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::SAMPLER_COUNT_OFFSET == 220);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::TEXTURE_COUNT_OFFSET == 224);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::UNK2_COUNT_OFFSET == 228);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::SYSTEM_KEY_COUNT_OFFSET == 232);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::SCENE_KEY_COUNT_OFFSET == 236);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::MATERIAL_KEY_COUNT_OFFSET == 240);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::MATERIAL_ELEMENTS_OFFSET == 248);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::CONSTANTS_OFFSET == 256);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::SAMPLERS_OFFSET == 264);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::TEXTURES_OFFSET == 272);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::UNKNOWNS2_OFFSET == 280);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::MATERIAL_ELEMENT_DEFAULTS_OFFSET == 288);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::SYSTEM_KEYS_OFFSET == 296);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::SCENE_KEYS_OFFSET == 304);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::MATERIAL_KEYS_OFFSET == 312);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::SYSTEM_VALUES_OFFSET == 320);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::SCENE_VALUES_OFFSET == 328);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::MATERIAL_VALUES_OFFSET == 336);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::SUBVIEW_VALUE1_OFFSET == 344);
  assert!(crate::native::client::graphics::kernel::ShaderPackage::SUBVIEW_VALUE2_OFFSET == 348);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::ShaderSceneKey>() == 16);
  assert!(align_of::<crate::native::client::graphics::kernel::ShaderSceneKey>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::ShaderSceneKey, key_crc) == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::ShaderSceneKey, value_crc) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::ShaderSubViewKey>() == 16);
  assert!(align_of::<crate::native::client::graphics::kernel::ShaderSubViewKey>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::ShaderSubViewKey, key_crc) == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::ShaderSubViewKey, value_crc) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::SwapChain>() == 120);
  assert!(align_of::<crate::native::client::graphics::kernel::SwapChain>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::SwapChain, width) == 56);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::SwapChain, height) == 60);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::SwapChain, back_buffer) == 88);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::SwapChain, depth_stencil) == 96);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::SwapChain, dxgi_swap_chain) == 104);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::Texture>() == 200);
  assert!(align_of::<crate::native::client::graphics::kernel::Texture>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::Texture, virtual_table) == 0);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::Texture, notifier) == 32);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::Texture, actual_width) == 56);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::Texture, actual_height) == 60);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::Texture, allocated_width) == 64);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::Texture, allocated_height) == 68);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::Texture, width3) == 72);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::Texture, height3) == 76);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::Texture, depth) == 80);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::Texture, mip_level) == 84);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::Texture, unk55) == 85);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::Texture, unk56) == 86);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::Texture, unk57) == 87);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::Texture, texture_format) == 88);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::Texture, flags) == 92);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::Texture, array_size) == 96);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::Texture, d3d11_texture2d) == 104);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::Texture,
      d3d11_shader_resource_view
    ) == 112
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::Texture, mip_render_targets) == 128);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::TextureMapResult>() == 16);
  assert!(align_of::<crate::native::client::graphics::kernel::TextureMapResult>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::TextureMapResult, row_pitch) == 0);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::TextureMapResult, depth_pitch) == 4);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::TextureMapResult, data) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::TextureMipRenderTarget>() == 64);
  assert!(align_of::<crate::native::client::graphics::kernel::TextureMipRenderTarget>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::TextureMipRenderTarget,
      d3d11_render_target_view_or_depth_stencil_view
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::VertexShader>() == 120);
  assert!(align_of::<crate::native::client::graphics::kernel::VertexShader>() == 8);
  assert!(crate::native::client::graphics::kernel::VertexShader::PV_SHADER_OFFSET == 0);
  assert!(crate::native::client::graphics::kernel::VertexShader::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::kernel::VertexShader::DECLARED_INPUTS_OFFSET == 96);
  assert!(crate::native::client::graphics::kernel::VertexShader::USED_INPUTS_OFFSET == 100);
  assert!(crate::native::client::graphics::kernel::VertexShader::DXBC_BLOB_OFFSET == 104);
  assert!(crate::native::client::graphics::kernel::VertexShader::DIRECT_X_OBJECT_OFFSET == 112);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::graphics::kernel::compute_shader_members::ComputeShaderVirtualTable>() == 32
  );
  assert!(
    align_of::<crate::native::client::graphics::kernel::compute_shader_members::ComputeShaderVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::compute_shader_members::ComputeShaderVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::compute_shader_members::ComputeShaderVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::compute_shader_members::ComputeShaderVirtualTable,
      inc_ref
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::compute_shader_members::ComputeShaderVirtualTable,
      dec_ref
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::device_members::CallbackManager>() == 64);
  assert!(align_of::<crate::native::client::graphics::kernel::device_members::CallbackManager>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::device_members::CallbackManager,
      lock
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::device_members::CallbackManager,
      entries
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::device_members::CallbackManager,
      capacity
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::device_members::CallbackManager,
      count
    ) == 60
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::device_members::callback_manager_members::Entry>() == 16);
  assert!(align_of::<crate::native::client::graphics::kernel::device_members::callback_manager_members::Entry>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::device_members::callback_manager_members::Entry,
      function
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::device_members::callback_manager_members::Entry,
      context
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::domain_shader_members::DomainShaderVirtualTable>() == 32);
  assert!(align_of::<crate::native::client::graphics::kernel::domain_shader_members::DomainShaderVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::domain_shader_members::DomainShaderVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::domain_shader_members::DomainShaderVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::domain_shader_members::DomainShaderVirtualTable,
      inc_ref
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::domain_shader_members::DomainShaderVirtualTable,
      dec_ref
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::graphics::kernel::geometry_shader_members::GeometryShaderVirtualTable>() == 32
  );
  assert!(
    align_of::<crate::native::client::graphics::kernel::geometry_shader_members::GeometryShaderVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::geometry_shader_members::GeometryShaderVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::geometry_shader_members::GeometryShaderVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::geometry_shader_members::GeometryShaderVirtualTable,
      inc_ref
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::geometry_shader_members::GeometryShaderVirtualTable,
      dec_ref
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::hull_shader_members::HullShaderVirtualTable>() == 32);
  assert!(align_of::<crate::native::client::graphics::kernel::hull_shader_members::HullShaderVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::hull_shader_members::HullShaderVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::hull_shader_members::HullShaderVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::hull_shader_members::HullShaderVirtualTable,
      inc_ref
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::hull_shader_members::HullShaderVirtualTable,
      dec_ref
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::notifier_base_members::NotifierBaseVirtualTable>() == 8);
  assert!(align_of::<crate::native::client::graphics::kernel::notifier_base_members::NotifierBaseVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::notifier_base_members::NotifierBaseVirtualTable,
      dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::notifier_members::NotifierVirtualTable>() == 24);
  assert!(align_of::<crate::native::client::graphics::kernel::notifier_members::NotifierVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::notifier_members::NotifierVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::notifier_members::NotifierVirtualTable,
      begin_frame
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::notifier_members::NotifierVirtualTable,
      end_frame
    ) == 16
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::pixel_shader_members::PixelShaderVirtualTable>() == 32);
  assert!(align_of::<crate::native::client::graphics::kernel::pixel_shader_members::PixelShaderVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::pixel_shader_members::PixelShaderVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::pixel_shader_members::PixelShaderVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::pixel_shader_members::PixelShaderVirtualTable,
      inc_ref
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::pixel_shader_members::PixelShaderVirtualTable,
      dec_ref
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::pv_shader_members::PVShaderVirtualTable>() == 32);
  assert!(align_of::<crate::native::client::graphics::kernel::pv_shader_members::PVShaderVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::pv_shader_members::PVShaderVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::pv_shader_members::PVShaderVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::pv_shader_members::PVShaderVirtualTable,
      inc_ref
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::pv_shader_members::PVShaderVirtualTable,
      dec_ref
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::pv_shader_members::ResourceEntry>() == 8);
  assert!(align_of::<crate::native::client::graphics::kernel::pv_shader_members::ResourceEntry>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::pv_shader_members::ResourceEntry,
      slot
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::pv_shader_members::ResourceEntry,
      size
    ) == 2
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::pv_shader_members::ResourceEntry,
      id
    ) == 4
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::shader_members::ShaderVirtualTable>() == 32);
  assert!(align_of::<crate::native::client::graphics::kernel::shader_members::ShaderVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::shader_members::ShaderVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::shader_members::ShaderVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::shader_members::ShaderVirtualTable,
      inc_ref
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::shader_members::ShaderVirtualTable,
      dec_ref
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::shader_node_members::ShaderPass>() == 8);
  assert!(align_of::<crate::native::client::graphics::kernel::shader_node_members::ShaderPass>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::shader_node_members::ShaderPass,
      vertex_shader
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::shader_node_members::ShaderPass,
      pixel_shader
    ) == 4
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::shader_package_members::ConstantSamplerUnknown>() == 12);
  assert!(align_of::<crate::native::client::graphics::kernel::shader_package_members::ConstantSamplerUnknown>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::shader_package_members::ConstantSamplerUnknown,
      crc
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::shader_package_members::ConstantSamplerUnknown,
      id
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::shader_package_members::ConstantSamplerUnknown,
      size
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::shader_package_members::ConstantSamplerUnknown,
      slot
    ) == 10
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::shader_package_members::MaterialElement>() == 8);
  assert!(align_of::<crate::native::client::graphics::kernel::shader_package_members::MaterialElement>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::shader_package_members::MaterialElement,
      crc
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::shader_package_members::MaterialElement,
      offset
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::shader_package_members::MaterialElement,
      size
    ) == 6
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::graphics::kernel::shader_package_members::ShaderPackageVirtualTable>() == 32
  );
  assert!(
    align_of::<crate::native::client::graphics::kernel::shader_package_members::ShaderPackageVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::shader_package_members::ShaderPackageVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::shader_package_members::ShaderPackageVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::shader_package_members::ShaderPackageVirtualTable,
      inc_ref
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::shader_package_members::ShaderPackageVirtualTable,
      dec_ref
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::texture_members::TextureVirtualTable>() == 32);
  assert!(align_of::<crate::native::client::graphics::kernel::texture_members::TextureVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::texture_members::TextureVirtualTable,
      inc_ref
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::texture_members::TextureVirtualTable,
      dec_ref
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::vertex_shader_members::VertexShaderVirtualTable>() == 32);
  assert!(align_of::<crate::native::client::graphics::kernel::vertex_shader_members::VertexShaderVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::vertex_shader_members::VertexShaderVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::vertex_shader_members::VertexShaderVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::vertex_shader_members::VertexShaderVirtualTable,
      inc_ref
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::vertex_shader_members::VertexShaderVirtualTable,
      dec_ref
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::physics::BoneCollisions>() == 120);
  assert!(align_of::<crate::native::client::graphics::physics::BoneCollisions>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::BoneCollisions,
      bone_collision_1
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::BoneCollisions,
      bone_collision_2
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::BoneCollisions,
      bone_collision_3
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::BoneCollisions,
      bone_collision_4
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::BoneCollisions,
      bone_collision_5
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::physics::BoneKineDriverModule>() == 160);
  assert!(align_of::<crate::native::client::graphics::physics::BoneKineDriverModule>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::physics::BoneKineDriverModule, skeleton) == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::BoneKineDriverModule,
      _partial_skeleton_entries
    ) == 32
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::physics::BonePhysicsModule>() == 1424);
  assert!(align_of::<crate::native::client::graphics::physics::BonePhysicsModule>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::BonePhysicsModule,
      skeleton_world_matrix
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::BonePhysicsModule,
      skeleton_inv_world_matrix
    ) == 80
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::physics::BonePhysicsModule, wind_scale) == 144);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::BonePhysicsModule,
      wind_variation
    ) == 148
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::physics::BonePhysicsModule, skeleton) == 152);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::BonePhysicsModule,
      bone_simulators
    ) == 160
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::BonePhysicsModule,
      bone_collisions
    ) == 280
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::BonePhysicsModule,
      _bone_physics_resource_handles
    ) == 400
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::BonePhysicsModule,
      frame_delta_time
    ) == 440
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::BonePhysicsModule,
      override_simulation_time
    ) == 1400
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::BonePhysicsModule,
      use_override_simulation_time
    ) == 1416
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::physics::BonePhysicsUpdater>() == 616);
  assert!(align_of::<crate::native::client::graphics::physics::BonePhysicsUpdater>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::BonePhysicsUpdater,
      collision_object_job
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::BonePhysicsUpdater,
      bone_simulator_job
    ) == 224
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::BonePhysicsUpdater,
      transform_updater_job
    ) == 416
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::physics::BonePhysicsUpdater, enabled) == 608);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::BonePhysicsUpdater,
      last_update_state
    ) == 609
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::physics::BoneSimulator>() == 1104);
  assert!(align_of::<crate::native::client::graphics::physics::BoneSimulator>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::physics::BoneSimulator, virtual_table) == 0);
  assert!(core::mem::offset_of!(crate::native::client::graphics::physics::BoneSimulator, group) == 16);
  assert!(core::mem::offset_of!(crate::native::client::graphics::physics::BoneSimulator, skeleton) == 24);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::BoneSimulator,
      character_position
    ) == 32
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::physics::BoneSimulator, gravity) == 48);
  assert!(core::mem::offset_of!(crate::native::client::graphics::physics::BoneSimulator, wind) == 64);
  assert!(core::mem::offset_of!(crate::native::client::graphics::physics::BoneSimulator, simulation_time) == 80);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::BoneSimulator,
      simulation_time_inv
    ) == 84
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::physics::BoneSimulator, constraint_loop) == 108);
  assert!(core::mem::offset_of!(crate::native::client::graphics::physics::BoneSimulator, collision_loop) == 110);
  assert!(core::mem::offset_of!(crate::native::client::graphics::physics::BoneSimulator, constraints) == 144);
  assert!(core::mem::offset_of!(crate::native::client::graphics::physics::BoneSimulator, is_started) == 246);
  assert!(core::mem::offset_of!(crate::native::client::graphics::physics::BoneSimulator, is_stopped) == 247);
  assert!(core::mem::offset_of!(crate::native::client::graphics::physics::BoneSimulator, is_reset) == 248);
  assert!(core::mem::offset_of!(crate::native::client::graphics::physics::BoneSimulator, is_simulating) == 1092);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::BoneSimulator,
      is_time_integrating
    ) == 1093
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::physics::BoneSimulator, is_collidable) == 1094);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::BoneSimulator,
      continuous_collisions
    ) == 1095
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::BoneSimulator,
      using_ground_plane
    ) == 1096
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::physics::BoneSimulator, fixed_length) == 1097);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::physics::BoneSimulators>() == 120);
  assert!(align_of::<crate::native::client::graphics::physics::BoneSimulators>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::BoneSimulators,
      bone_simulator_1
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::BoneSimulators,
      bone_simulator_2
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::BoneSimulators,
      bone_simulator_3
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::BoneSimulators,
      bone_simulator_4
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::BoneSimulators,
      bone_simulator_5
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::physics::CollisionBase>() == 144);
  assert!(align_of::<crate::native::client::graphics::physics::CollisionBase>() == 8);
  assert!(crate::native::client::graphics::physics::CollisionBase::REFERENCED_CLASS_BASE_OFFSET == 0);
  assert!(crate::native::client::graphics::physics::CollisionBase::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::physics::CollisionBase::SHAPE_OFFSET == 128);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::physics::CollisionCapsule>() == 288);
  assert!(align_of::<crate::native::client::graphics::physics::CollisionCapsule>() == 8);
  assert!(crate::native::client::graphics::physics::CollisionCapsule::COLLISION_BASE_OFFSET == 0);
  assert!(crate::native::client::graphics::physics::CollisionCapsule::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::physics::CollisionEllipsoid>() == 352);
  assert!(align_of::<crate::native::client::graphics::physics::CollisionEllipsoid>() == 8);
  assert!(crate::native::client::graphics::physics::CollisionEllipsoid::COLLISION_BASE_OFFSET == 0);
  assert!(crate::native::client::graphics::physics::CollisionEllipsoid::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::physics::CollisionNormalPlane>() == 272);
  assert!(align_of::<crate::native::client::graphics::physics::CollisionNormalPlane>() == 8);
  assert!(crate::native::client::graphics::physics::CollisionNormalPlane::COLLISION_PLANE_OFFSET == 0);
  assert!(crate::native::client::graphics::physics::CollisionNormalPlane::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::physics::CollisionPlane>() == 224);
  assert!(align_of::<crate::native::client::graphics::physics::CollisionPlane>() == 8);
  assert!(crate::native::client::graphics::physics::CollisionPlane::COLLISION_BASE_OFFSET == 0);
  assert!(crate::native::client::graphics::physics::CollisionPlane::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::physics::CollisionSphere>() == 208);
  assert!(align_of::<crate::native::client::graphics::physics::CollisionSphere>() == 8);
  assert!(crate::native::client::graphics::physics::CollisionSphere::COLLISION_BASE_OFFSET == 0);
  assert!(crate::native::client::graphics::physics::CollisionSphere::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::physics::CollisionThreePointPlane>() == 288);
  assert!(align_of::<crate::native::client::graphics::physics::CollisionThreePointPlane>() == 8);
  assert!(crate::native::client::graphics::physics::CollisionThreePointPlane::COLLISION_PLANE_OFFSET == 0);
  assert!(crate::native::client::graphics::physics::CollisionThreePointPlane::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::physics::ConstraintAttract>() == 96);
  assert!(align_of::<crate::native::client::graphics::physics::ConstraintAttract>() == 8);
  assert!(crate::native::client::graphics::physics::ConstraintAttract::CONSTRAINT_BASE_OFFSET == 0);
  assert!(crate::native::client::graphics::physics::ConstraintAttract::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::physics::ConstraintBase>() == 24);
  assert!(align_of::<crate::native::client::graphics::physics::ConstraintBase>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::physics::ConstraintBase, virtual_table) == 0);
  assert!(core::mem::offset_of!(crate::native::client::graphics::physics::ConstraintBase, skeleton) == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::physics::ConstraintBase, type_) == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::physics::ConstraintPin>() == 80);
  assert!(align_of::<crate::native::client::graphics::physics::ConstraintPin>() == 8);
  assert!(crate::native::client::graphics::physics::ConstraintPin::CONSTRAINT_BASE_OFFSET == 0);
  assert!(crate::native::client::graphics::physics::ConstraintPin::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::physics::ConstraintSpring>() == 56);
  assert!(align_of::<crate::native::client::graphics::physics::ConstraintSpring>() == 8);
  assert!(crate::native::client::graphics::physics::ConstraintSpring::CONSTRAINT_BASE_OFFSET == 0);
  assert!(crate::native::client::graphics::physics::ConstraintSpring::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::graphics::physics::bone_kine_driver_module_members::PartialSkeletonEntry>() == 24
  );
  assert!(
    align_of::<crate::native::client::graphics::physics::bone_kine_driver_module_members::PartialSkeletonEntry>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::bone_kine_driver_module_members::PartialSkeletonEntry,
      kine_driver_resource_handle
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::graphics::physics::bone_physics_updater_members::CollisionObjectJobData>() == 8
  );
  assert!(
    align_of::<crate::native::client::graphics::physics::bone_physics_updater_members::CollisionObjectJobData>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::bone_physics_updater_members::CollisionObjectJobData,
      collision_object
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::graphics::physics::bone_physics_updater_members::UpdateBoneSimulatorJobData>() ==
      16
  );
  assert!(
    align_of::<crate::native::client::graphics::physics::bone_physics_updater_members::UpdateBoneSimulatorJobData>() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::bone_physics_updater_members::UpdateBoneSimulatorJobData,
      bone_simulator
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::bone_physics_updater_members::UpdateBoneSimulatorJobData,
      bone_physics_module
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::graphics::physics::bone_simulator_members::BoneSimulatorVirtualTable>() == 16
  );
  assert!(
    align_of::<crate::native::client::graphics::physics::bone_simulator_members::BoneSimulatorVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::bone_simulator_members::BoneSimulatorVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::bone_simulator_members::BoneSimulatorVirtualTable,
      clear_skeleton
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::graphics::physics::collision_base_members::CollisionBaseVirtualTable>() == 32
  );
  assert!(
    align_of::<crate::native::client::graphics::physics::collision_base_members::CollisionBaseVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::collision_base_members::CollisionBaseVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::collision_base_members::CollisionBaseVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::collision_base_members::CollisionBaseVirtualTable,
      inc_ref
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::collision_base_members::CollisionBaseVirtualTable,
      dec_ref
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::graphics::physics::collision_capsule_members::CollisionCapsuleVirtualTable>() ==
      32
  );
  assert!(
    align_of::<crate::native::client::graphics::physics::collision_capsule_members::CollisionCapsuleVirtualTable>() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::collision_capsule_members::CollisionCapsuleVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::collision_capsule_members::CollisionCapsuleVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::collision_capsule_members::CollisionCapsuleVirtualTable,
      inc_ref
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::collision_capsule_members::CollisionCapsuleVirtualTable,
      dec_ref
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::graphics::physics::collision_ellipsoid_members::CollisionEllipsoidVirtualTable>() ==
      32
  );
  assert!(
    align_of::<crate::native::client::graphics::physics::collision_ellipsoid_members::CollisionEllipsoidVirtualTable>() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::collision_ellipsoid_members::CollisionEllipsoidVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::collision_ellipsoid_members::CollisionEllipsoidVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::collision_ellipsoid_members::CollisionEllipsoidVirtualTable,
      inc_ref
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::collision_ellipsoid_members::CollisionEllipsoidVirtualTable,
      dec_ref
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::graphics::physics::collision_normal_plane_members::CollisionNormalPlaneVirtualTable>(
    ) == 32
  );
  assert!(
    align_of::<
      crate::native::client::graphics::physics::collision_normal_plane_members::CollisionNormalPlaneVirtualTable
    >() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::collision_normal_plane_members::CollisionNormalPlaneVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::collision_normal_plane_members::CollisionNormalPlaneVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::collision_normal_plane_members::CollisionNormalPlaneVirtualTable,
      inc_ref
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::collision_normal_plane_members::CollisionNormalPlaneVirtualTable,
      dec_ref
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::graphics::physics::collision_plane_members::CollisionPlaneVirtualTable>() == 32
  );
  assert!(
    align_of::<crate::native::client::graphics::physics::collision_plane_members::CollisionPlaneVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::collision_plane_members::CollisionPlaneVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::collision_plane_members::CollisionPlaneVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::collision_plane_members::CollisionPlaneVirtualTable,
      inc_ref
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::collision_plane_members::CollisionPlaneVirtualTable,
      dec_ref
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::graphics::physics::collision_sphere_members::CollisionSphereVirtualTable>() == 32
  );
  assert!(
    align_of::<crate::native::client::graphics::physics::collision_sphere_members::CollisionSphereVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::collision_sphere_members::CollisionSphereVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::collision_sphere_members::CollisionSphereVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::collision_sphere_members::CollisionSphereVirtualTable,
      inc_ref
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::collision_sphere_members::CollisionSphereVirtualTable,
      dec_ref
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::physics::collision_three_point_plane_members::CollisionThreePointPlaneVirtualTable>() == 32);
  assert!(align_of::<crate::native::client::graphics::physics::collision_three_point_plane_members::CollisionThreePointPlaneVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::physics::collision_three_point_plane_members::CollisionThreePointPlaneVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::graphics::physics::collision_three_point_plane_members::CollisionThreePointPlaneVirtualTable, cleanup) == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::physics::collision_three_point_plane_members::CollisionThreePointPlaneVirtualTable, inc_ref) == 16);
  assert!(core::mem::offset_of!(crate::native::client::graphics::physics::collision_three_point_plane_members::CollisionThreePointPlaneVirtualTable, dec_ref) == 24);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::graphics::physics::constraint_attract_members::ConstraintAttractVirtualTable>() ==
      16
  );
  assert!(
    align_of::<crate::native::client::graphics::physics::constraint_attract_members::ConstraintAttractVirtualTable>() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::constraint_attract_members::ConstraintAttractVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::constraint_attract_members::ConstraintAttractVirtualTable,
      reset_skeleton
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::graphics::physics::constraint_base_members::ConstraintBaseVirtualTable>() == 16
  );
  assert!(
    align_of::<crate::native::client::graphics::physics::constraint_base_members::ConstraintBaseVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::constraint_base_members::ConstraintBaseVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::constraint_base_members::ConstraintBaseVirtualTable,
      reset_skeleton
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::graphics::physics::constraint_pin_members::ConstraintPinVirtualTable>() == 16
  );
  assert!(
    align_of::<crate::native::client::graphics::physics::constraint_pin_members::ConstraintPinVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::constraint_pin_members::ConstraintPinVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::constraint_pin_members::ConstraintPinVirtualTable,
      reset_skeleton
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::graphics::physics::constraint_spring_members::ConstraintSpringVirtualTable>() ==
      16
  );
  assert!(
    align_of::<crate::native::client::graphics::physics::constraint_spring_members::ConstraintSpringVirtualTable>() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::constraint_spring_members::ConstraintSpringVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::physics::constraint_spring_members::ConstraintSpringVirtualTable,
      reset_skeleton
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::post_effect::PostEffectChain>() == 56);
  assert!(align_of::<crate::native::client::graphics::post_effect::PostEffectChain>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::post_effect::PostEffectChain, parts) == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectChain,
      part_count
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectChain,
      common_parameter_index
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectChain,
      common_buffer
    ) == 40
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::post_effect::PostEffectChain, scale) == 48);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectChain,
      enabled_part_mask
    ) == 52
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::post_effect::PostEffectColorFilterDarkBlend>() == 208);
  assert!(align_of::<crate::native::client::graphics::post_effect::PostEffectColorFilterDarkBlend>() == 8);
  assert!(crate::native::client::graphics::post_effect::PostEffectColorFilterDarkBlend::POST_EFFECT_PART_OFFSET == 0);
  assert!(crate::native::client::graphics::post_effect::PostEffectColorFilterDarkBlend::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::post_effect::PostEffectColorFilterDarkBlend::_LUT_TEXTURES_OFFSET == 160);
  assert!(crate::native::client::graphics::post_effect::PostEffectColorFilterDarkBlend::LUT_INDEX_OFFSET == 184);
  assert!(
    crate::native::client::graphics::post_effect::PostEffectColorFilterDarkBlend::MATRIX_PARAMETER_INDEX_OFFSET == 188
  );
  assert!(
    crate::native::client::graphics::post_effect::PostEffectColorFilterDarkBlend::LUT_PARAMETER_INDEX_OFFSET == 192
  );
  assert!(
    crate::native::client::graphics::post_effect::PostEffectColorFilterDarkBlend::LUT_SAMPLER_INDEX_OFFSET == 196
  );
  assert!(
    crate::native::client::graphics::post_effect::PostEffectColorFilterDarkBlend::DARK_MATRIX_PARAMETER_INDEX_OFFSET ==
      200
  );
  assert!(
    crate::native::client::graphics::post_effect::PostEffectColorFilterDarkBlend::DARK_PARAMETER_INDEX_OFFSET == 204
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::post_effect::PostEffectDepthOfFieldCocLut>() == 248);
  assert!(align_of::<crate::native::client::graphics::post_effect::PostEffectDepthOfFieldCocLut>() == 8);
  assert!(crate::native::client::graphics::post_effect::PostEffectDepthOfFieldCocLut::POST_EFFECT_PART_OFFSET == 0);
  assert!(crate::native::client::graphics::post_effect::PostEffectDepthOfFieldCocLut::VIRTUAL_TABLE_OFFSET == 0);
  assert!(
    crate::native::client::graphics::post_effect::PostEffectDepthOfFieldCocLut::WEIGHT_PARAMETER_INDEX_OFFSET == 160
  );
  assert!(
    crate::native::client::graphics::post_effect::PostEffectDepthOfFieldCocLut::COC_PARAMETER_INDEX_OFFSET == 164
  );
  assert!(crate::native::client::graphics::post_effect::PostEffectDepthOfFieldCocLut::LUT_SAMPLER_INDEX_OFFSET == 168);
  assert!(
    crate::native::client::graphics::post_effect::PostEffectDepthOfFieldCocLut::COC_PARAMETER_BUFFER_OFFSET == 176
  );
  assert!(
    crate::native::client::graphics::post_effect::PostEffectDepthOfFieldCocLut::DISABLED_COC_PARAMETER_BUFFER_OFFSET ==
      184
  );
  assert!(
    crate::native::client::graphics::post_effect::PostEffectDepthOfFieldCocLut::NEAR_FOCUS_DISTANCE_OFFSET == 192
  );
  assert!(crate::native::client::graphics::post_effect::PostEffectDepthOfFieldCocLut::NEAR_PLANE_OFFSET == 196);
  assert!(crate::native::client::graphics::post_effect::PostEffectDepthOfFieldCocLut::FAR_FOCUS_DISTANCE_OFFSET == 200);
  assert!(crate::native::client::graphics::post_effect::PostEffectDepthOfFieldCocLut::FAR_BLUR_DISTANCE_OFFSET == 204);
  assert!(crate::native::client::graphics::post_effect::PostEffectDepthOfFieldCocLut::NEAR_BLUR_RATE_OFFSET == 208);
  assert!(crate::native::client::graphics::post_effect::PostEffectDepthOfFieldCocLut::FAR_BLUR_RATE_OFFSET == 212);
  assert!(crate::native::client::graphics::post_effect::PostEffectDepthOfFieldCocLut::EFFECT_MASK_RATE_OFFSET == 216);
  assert!(crate::native::client::graphics::post_effect::PostEffectDepthOfFieldCocLut::FOCAL_LENGTH_OFFSET == 220);
  assert!(crate::native::client::graphics::post_effect::PostEffectDepthOfFieldCocLut::FOCUS_DISTANCE_OFFSET == 224);
  assert!(crate::native::client::graphics::post_effect::PostEffectDepthOfFieldCocLut::F_NUMBER_OFFSET == 228);
  assert!(
    crate::native::client::graphics::post_effect::PostEffectDepthOfFieldCocLut::PREVIOUS_FRAME_WEIGHT_OFFSET == 236
  );
  assert!(
    crate::native::client::graphics::post_effect::PostEffectDepthOfFieldCocLut::PREVIOUS_RANGE_SCALE_OFFSET == 240
  );
  assert!(crate::native::client::graphics::post_effect::PostEffectDepthOfFieldCocLut::RESET_HISTORY_OFFSET == 244);
  assert!(
    crate::native::client::graphics::post_effect::PostEffectDepthOfFieldCocLut::USE_MANUAL_DEPTH_OF_FIELD_OFFSET == 245
  );
  assert!(crate::native::client::graphics::post_effect::PostEffectDepthOfFieldCocLut::DISABLE_COC_OFFSET == 246);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::post_effect::PostEffectDepthOfFieldParameters>() == 52);
  assert!(align_of::<crate::native::client::graphics::post_effect::PostEffectDepthOfFieldParameters>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectDepthOfFieldParameters,
      use_updated_depth_of_field
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectDepthOfFieldParameters,
      use_manual_depth_of_field
    ) == 1
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectDepthOfFieldParameters,
      use_focus_distance_override
    ) == 2
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectDepthOfFieldParameters,
      near_focus_distance
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectDepthOfFieldParameters,
      far_focus_distance
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectDepthOfFieldParameters,
      far_blur_distance
    ) == 12
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectDepthOfFieldParameters,
      near_blur_rate
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectDepthOfFieldParameters,
      far_blur_rate
    ) == 20
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectDepthOfFieldParameters,
      effect_mask_rate
    ) == 28
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectDepthOfFieldParameters,
      focus_distance
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectDepthOfFieldParameters,
      f_number
    ) == 36
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectDepthOfFieldParameters,
      coc_normalization_divisor
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectDepthOfFieldParameters,
      previous_frame_weight
    ) == 44
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectDepthOfFieldParameters,
      previous_range_scale
    ) == 48
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::post_effect::PostEffectManager>() == 18624);
  assert!(align_of::<crate::native::client::graphics::post_effect::PostEffectManager>() == 8);
  assert!(crate::native::client::graphics::post_effect::PostEffectManager::SINGLETON_OFFSET == 0);
  assert!(crate::native::client::graphics::post_effect::PostEffectManager::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::post_effect::PostEffectManager::NOTIFIER_OFFSET == 8);
  assert!(crate::native::client::graphics::post_effect::PostEffectManager::DEPTH_OF_FIELD_CHAIN_OFFSET == 1160);
  assert!(crate::native::client::graphics::post_effect::PostEffectManager::DEPTH_OF_FIELD_CO_C_CHAIN_OFFSET == 1216);
  assert!(crate::native::client::graphics::post_effect::PostEffectManager::UPDATED_DEPTH_OF_FIELD_CHAIN_OFFSET == 1272);
  assert!(crate::native::client::graphics::post_effect::PostEffectManager::COLOR_FILTER_CHAIN_OFFSET == 1496);
  assert!(crate::native::client::graphics::post_effect::PostEffectManager::VIGNETTING_CHAIN_OFFSET == 1552);
  assert!(crate::native::client::graphics::post_effect::PostEffectManager::SCENE_INPUT_OFFSET == 16400);
  assert!(crate::native::client::graphics::post_effect::PostEffectManager::DEPTH_OFFSET == 16432);
  assert!(crate::native::client::graphics::post_effect::PostEffectManager::SCENE_OUTPUT_OFFSET == 16504);
  assert!(crate::native::client::graphics::post_effect::PostEffectManager::UNK40A0_OFFSET == 16544);
  assert!(crate::native::client::graphics::post_effect::PostEffectManager::UNK40A8_OFFSET == 16552);
  assert!(crate::native::client::graphics::post_effect::PostEffectManager::UNK40B0_OFFSET == 16560);
  assert!(crate::native::client::graphics::post_effect::PostEffectManager::UNK40B8_OFFSET == 16568);
  assert!(crate::native::client::graphics::post_effect::PostEffectManager::UNK40C8_OFFSET == 16584);
  assert!(crate::native::client::graphics::post_effect::PostEffectManager::UNK40D0_OFFSET == 16592);
  assert!(crate::native::client::graphics::post_effect::PostEffectManager::INITIALIZED_EFFECTS_OFFSET == 17424);
  assert!(crate::native::client::graphics::post_effect::PostEffectManager::FLAGS_OFFSET == 17520);
  assert!(crate::native::client::graphics::post_effect::PostEffectManager::DEPTH_OF_FIELD_OFFSET == 18152);
  assert!(crate::native::client::graphics::post_effect::PostEffectManager::COLOR_FILTER_CURVE_OFFSET == 18204);
  assert!(crate::native::client::graphics::post_effect::PostEffectManager::COLOR_FILTER_OFFSET == 18220);
  assert!(crate::native::client::graphics::post_effect::PostEffectManager::VIGNETTING_OFFSET == 18440);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::post_effect::PostEffectPart>() == 160);
  assert!(align_of::<crate::native::client::graphics::post_effect::PostEffectPart>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectPart,
      virtual_table
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectPart,
      pixel_shader
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectPart,
      parameter_data
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectPart,
      constant_buffer_bindings
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectPart,
      sampler_bindings
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectPart,
      input_texture
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectPart,
      _output_textures
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectPart,
      parameter_count
    ) == 140
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectPart,
      sampler_count
    ) == 141
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectPart,
      output_count
    ) == 142
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectPart,
      vertex_shader_index
    ) == 148
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::post_effect::PostEffectPart, flags) == 152);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::post_effect::PostEffectResources>() == 208);
  assert!(align_of::<crate::native::client::graphics::post_effect::PostEffectResources>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectResources,
      _vertex_shaders
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectResources,
      vertex_declaration
    ) == 144
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectResources,
      vertex_buffer
    ) == 152
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectResources,
      param_buffer
    ) == 168
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectResources,
      sampling_offset_buffer
    ) == 184
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectResources,
      dynamic_viewport_resolution_buffer
    ) == 200
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::post_effect::PostEffectVignettingParameters>() == 24);
  assert!(align_of::<crate::native::client::graphics::post_effect::PostEffectVignettingParameters>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectVignettingParameters,
      aspect_ratio_blend
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectVignettingParameters,
      radius_squared
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectVignettingParameters,
      falloff
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::PostEffectVignettingParameters,
      color
    ) == 12
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::post_effect::post_effect_color_filter_dark_blend_members::PostEffectColorFilterDarkBlendVirtualTable>() == 48);
  assert!(align_of::<crate::native::client::graphics::post_effect::post_effect_color_filter_dark_blend_members::PostEffectColorFilterDarkBlendVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::post_effect::post_effect_color_filter_dark_blend_members::PostEffectColorFilterDarkBlendVirtualTable, resolve) == 24);
  assert!(core::mem::offset_of!(crate::native::client::graphics::post_effect::post_effect_color_filter_dark_blend_members::PostEffectColorFilterDarkBlendVirtualTable, is_valid) == 32);
  assert!(core::mem::offset_of!(crate::native::client::graphics::post_effect::post_effect_color_filter_dark_blend_members::PostEffectColorFilterDarkBlendVirtualTable, draw) == 40);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::post_effect::post_effect_depth_of_field_coc_lut_members::PostEffectDepthOfFieldCocLutVirtualTable>() == 48);
  assert!(align_of::<crate::native::client::graphics::post_effect::post_effect_depth_of_field_coc_lut_members::PostEffectDepthOfFieldCocLutVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::post_effect::post_effect_depth_of_field_coc_lut_members::PostEffectDepthOfFieldCocLutVirtualTable, resolve) == 24);
  assert!(core::mem::offset_of!(crate::native::client::graphics::post_effect::post_effect_depth_of_field_coc_lut_members::PostEffectDepthOfFieldCocLutVirtualTable, is_valid) == 32);
  assert!(core::mem::offset_of!(crate::native::client::graphics::post_effect::post_effect_depth_of_field_coc_lut_members::PostEffectDepthOfFieldCocLutVirtualTable, draw) == 40);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::graphics::post_effect::post_effect_manager_members::ColorFilterParameters>() ==
      112
  );
  assert!(
    align_of::<crate::native::client::graphics::post_effect::post_effect_manager_members::ColorFilterParameters>() == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::post_effect_manager_members::ColorFilterParameters,
      _matrix
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::post_effect_manager_members::ColorFilterParameters,
      _dark_matrix
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::post_effect_manager_members::ColorFilterParameters,
      dark_parameters
    ) == 96
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::post_effect_manager_members::ColorFilterParameters,
      strength
    ) == 108
  );
};
