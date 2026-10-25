// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ColliderStreamedVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: WantUnload"]
  pub want_unload: u64,
  #[doc = "source-name: Load"]
  pub load: u64,
  #[doc = "source-name: Unload"]
  pub unload: u64,
  #[doc = "source-name: GetMaterial"]
  pub get_material: u64,
  #[doc = "source-name: GetMaterialId"]
  pub get_material_id: u64,
  #[doc = "source-name: GetMaterialMask"]
  pub get_material_mask: u64,
  #[doc = "source-name: SetMaterial"]
  pub set_material: u64,
  #[doc = "source-name: SetTranslation"]
  pub set_translation: u64,
  #[doc = "source-name: GetTranslation"]
  pub get_translation: u64,
  #[doc = "source-name: GetWorldBB"]
  pub get_world_bb: u64,
  #[doc = "source-name: GetBoundingBox"]
  pub get_bounding_box: u64,
  #[doc = "source-name: SetRotation"]
  pub set_rotation: u64,
  #[doc = "source-name: GetRotation"]
  pub get_rotation: u64,
  #[doc = "source-name: SetScale"]
  pub set_scale: u64,
  #[doc = "source-name: GetScale"]
  pub get_scale: u64,
  #[doc = "source-name: GetWorldTransform"]
  pub get_world_transform: u64,
  #[doc = "source-name: GetInvWorldTransform"]
  pub get_inv_world_transform: u64,
  #[doc = "source-name: GetColliderType"]
  pub get_collider_type: u64,
  #[doc = "source-name: Update"]
  pub update: u64,
  #[doc = "source-name: LoadInProgress"]
  pub load_in_progress: u64,
  #[doc = "source-name: Raycast"]
  pub raycast: u64,
  #[doc = "source-name: IsInsideCheckLayer"]
  pub is_inside_check_layer: u64,
  #[doc = "source-name: IsInside"]
  pub is_inside: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ColliderStreamedVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Object)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_BOUNDING_BOX_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Math.AABB))->void";
  pub const GET_BOUNDING_BOX_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_COLLIDER_TYPE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed))->global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderType";
  pub const GET_COLLIDER_TYPE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_INV_WORLD_TRANSFORM_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed),None:pointer(global::System.Numerics.Matrix4x4))->void";
  pub const GET_INV_WORLD_TRANSFORM_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_MATERIAL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed),None:pointer(ulong),None:pointer(ulong))->void";
  pub const GET_MATERIAL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_MATERIAL_ID_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed))->ulong";
  pub const GET_MATERIAL_ID_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_MATERIAL_MASK_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed))->ulong";
  pub const GET_MATERIAL_MASK_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ROTATION_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed),None:pointer(global::System.Numerics.Vector3))->void";
  pub const GET_ROTATION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_SCALE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed),None:pointer(global::System.Numerics.Vector3))->void";
  pub const GET_SCALE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_TRANSLATION_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed),None:pointer(global::System.Numerics.Vector3))->void";
  pub const GET_TRANSLATION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_WORLD_BB_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Math.AABB))->void";
  pub const GET_WORLD_BB_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_WORLD_TRANSFORM_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed),None:pointer(global::System.Numerics.Matrix4x4))->void";
  pub const GET_WORLD_TRANSFORM_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_INSIDE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed),None:pointer(global::System.Numerics.Vector3))->bool";
  pub const IS_INSIDE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_INSIDE_CHECK_LAYER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed),None:ulong,None:pointer(global::System.Numerics.Vector3))->bool";
  pub const IS_INSIDE_CHECK_LAYER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const LOAD_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed),None:pointer(byte))->void";
  pub const LOAD_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const LOAD_IN_PROGRESS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed))->bool";
  pub const LOAD_IN_PROGRESS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RAYCAST_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.RaycastHit),None:ulong,None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.RaycastParams))->bool";
  pub const RAYCAST_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_MATERIAL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed),None:ulong,None:ulong)->void";
  pub const SET_MATERIAL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_ROTATION_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed),None:pointer(global::System.Numerics.Vector3))->void";
  pub const SET_ROTATION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_SCALE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed),None:pointer(global::System.Numerics.Vector3))->void";
  pub const SET_SCALE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_TRANSLATION_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed),None:pointer(global::System.Numerics.Vector3))->void";
  pub const SET_TRANSLATION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UNLOAD_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed))->void";
  pub const UNLOAD_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed))->bool";
  pub const UPDATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const WANT_UNLOAD_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed))->bool";
  pub const WANT_UNLOAD_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
