// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct UserFileManagerVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  pub __pad_0: [u8; 16],
  #[doc = "source-name: Load"]
  pub load: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UserFileManagerVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.UserFileManager))->pointer(global::FFXIVClientStructs.FFXIV.Client.System.Resource.ResourceEventListener)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const LOAD_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.UserFileManager),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.ResourceHandle))->void";
  pub const LOAD_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
