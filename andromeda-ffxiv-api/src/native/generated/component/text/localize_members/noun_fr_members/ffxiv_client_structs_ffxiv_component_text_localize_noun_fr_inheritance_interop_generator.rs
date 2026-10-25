// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct NounFrVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: Resolve"]
  pub resolve: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounFrVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.Text.Localize.NounFr),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Component.Text.Localize.Noun)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESOLVE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.Text.Localize.NounFr),None:pointer(global::FFXIVClientStructs.FFXIV.Component.Text.Localize.NounParams),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String))->bool";
  pub const RESOLVE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
