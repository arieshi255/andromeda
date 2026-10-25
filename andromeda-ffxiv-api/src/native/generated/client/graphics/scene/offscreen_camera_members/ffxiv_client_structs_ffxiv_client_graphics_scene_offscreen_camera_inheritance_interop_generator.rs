// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct OffscreenCameraVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: CleanupRender"]
  pub cleanup_render: u64,
  #[doc = "source-name: GetObjectType"]
  pub get_object_type: u64,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: UpdateRender"]
  pub update_render: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OffscreenCameraVirtualTable {
  pub const CLEANUP_RENDER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.OffscreenCamera))->void";
  pub const CLEANUP_RENDER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.OffscreenCamera),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Object)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_OBJECT_TYPE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.OffscreenCamera))->global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.ObjectType";
  pub const GET_OBJECT_TYPE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_RENDER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.OffscreenCamera))->void";
  pub const UPDATE_RENDER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
