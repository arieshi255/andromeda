// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BakePlateRendererVirtualTable {
  pub __pad_0: [u8; 16],
  #[doc = "source-name: Draw"]
  pub draw: u64,
  #[doc = "source-name: PrepareNode"]
  pub prepare_node: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BakePlateRendererVirtualTable {
  pub const DRAW_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonNamePlate.BakePlateRenderer),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkTextNode))->void";
  pub const DRAW_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const PREPARE_NODE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonNamePlate.BakePlateRenderer),None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.AddonNamePlate.TextDrawArea),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkFontManager.FontSet),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkTextNode))->void";
  pub const PREPARE_NODE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
