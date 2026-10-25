// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MeshPCBVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: GetBoundsMin"]
  pub get_bounds_min: u64,
  #[doc = "source-name: GetBoundsMax"]
  pub get_bounds_max: u64,
  #[doc = "source-name: Intersect"]
  pub intersect: u64,
  #[doc = "source-name: GetNumPrimitives"]
  pub get_num_primitives: u64,
  #[doc = "source-name: GetNumVertices"]
  pub get_num_vertices: u64,
  #[doc = "source-name: GatherVertices"]
  pub gather_vertices: u64,
  #[doc = "source-name: GetPrimitives"]
  pub get_primitives: u64,
  #[doc = "source-name: GetAABB"]
  pub get_aabb: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MeshPCBVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.MeshPCB),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Object)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GATHER_VERTICES_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.MeshPCB),None:pointer(global::System.Numerics.Matrix4x4),None:pointer(global::System.Numerics.Vector3))->void";
  pub const GATHER_VERTICES_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_AABB_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.MeshPCB),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Math.AABB))->void";
  pub const GET_AABB_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_BOUNDS_MAX_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.MeshPCB))->pointer(global::System.Numerics.Vector3)";
  pub const GET_BOUNDS_MAX_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_BOUNDS_MIN_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.MeshPCB))->pointer(global::System.Numerics.Vector3)";
  pub const GET_BOUNDS_MIN_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_NUM_PRIMITIVES_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.MeshPCB))->ushort";
  pub const GET_NUM_PRIMITIVES_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_NUM_VERTICES_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.MeshPCB))->uint";
  pub const GET_NUM_VERTICES_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_PRIMITIVES_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.MeshPCB))->pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Mesh.Primitive)";
  pub const GET_PRIMITIVES_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const INTERSECT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.MeshPCB),None:pointer(global::System.Numerics.Matrix4x4),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.RaycastHit),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.RaycastParams))->bool";
  pub const INTERSECT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
