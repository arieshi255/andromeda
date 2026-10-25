// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CharacterDataVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: ClassJobChanged"]
  pub class_job_changed: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterDataVirtualTable {
  pub const CLASS_JOB_CHANGED_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.CharacterData),None:byte,None:byte)->void";
  pub const CLASS_JOB_CHANGED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.CharacterData),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.CharacterData)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
