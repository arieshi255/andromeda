// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkManagedInterfaceVirtualTable {
  #[doc = "source-name: ManagedInvoke"]
  pub managed_invoke: u64,
  #[doc = "source-name: ManagedHide"]
  pub managed_hide: u64,
  #[doc = "source-name: GetManagedUnitBase"]
  pub get_managed_unit_base: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkManagedInterfaceVirtualTable {
  pub const GET_MANAGED_UNIT_BASE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkManagedInterface))->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase)";
  pub const GET_MANAGED_UNIT_BASE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const MANAGED_HIDE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkManagedInterface))->void";
  pub const MANAGED_HIDE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const MANAGED_INVOKE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkManagedInterface),None:int,None:pointer(void),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode))->bool";
  pub const MANAGED_INVOKE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
