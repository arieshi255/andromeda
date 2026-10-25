// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RenderTargetManagerVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: BeginFrame"]
  pub begin_frame: u64,
  #[doc = "source-name: EndFrame"]
  pub end_frame: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManagerVirtualTable {
  pub const BEGIN_FRAME_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Render.RenderTargetManager))->void";
  pub const BEGIN_FRAME_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Render.RenderTargetManager),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.NotifierBase)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const END_FRAME_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Render.RenderTargetManager))->void";
  pub const END_FRAME_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
