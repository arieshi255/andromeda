// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ShaderManager {
    pub __pad_0: [u8; 8],
    #[doc = "source-name: _shaderPackageResourceHandles"]
    pub _shader_package_resource_handles: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_shaderpackageresourcehandle; 60],
    #[doc = "source-name: CopyEnvLocationShaderCodeResourceHandle"]
    pub copy_env_location_shader_code_resource_handle: *mut crate::native::client::system::resource::handle::ShaderCodeResourceHandle,
}
