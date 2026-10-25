// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SceneWrapperVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: Clear"]
  pub clear: u64,
  #[doc = "source-name: SetStreamingSphere"]
  pub set_streaming_sphere: u64,
  #[doc = "source-name: HasLoadingColliders"]
  pub has_loading_colliders: u64,
  #[doc = "source-name: AddColliderStreamed"]
  pub add_collider_streamed: u64,
  #[doc = "source-name: AddColliderMesh"]
  pub add_collider_mesh: u64,
  #[doc = "source-name: AddColliderMeshCylinder"]
  pub add_collider_mesh_cylinder: u64,
  #[doc = "source-name: AddColliderBox"]
  pub add_collider_box: u64,
  #[doc = "source-name: AddColliderCylinder"]
  pub add_collider_cylinder: u64,
  #[doc = "source-name: AddColliderSphere"]
  pub add_collider_sphere: u64,
  #[doc = "source-name: AddColliderPlane"]
  pub add_collider_plane: u64,
  #[doc = "source-name: AddColliderPlaneTwoSided"]
  pub add_collider_plane_two_sided: u64,
  #[doc = "source-name: RemoveCollider"]
  pub remove_collider: u64,
  #[doc = "source-name: UpdateColliders"]
  pub update_colliders: u64,
  #[doc = "source-name: Raycast"]
  pub raycast: u64,
  #[doc = "source-name: ExecuteForEachIntersecting"]
  pub execute_for_each_intersecting: u64,
  #[doc = "source-name: FindContainingCollidersCheckLayer"]
  pub find_containing_colliders_check_layer: u64,
  #[doc = "source-name: FindContainingColliders"]
  pub find_containing_colliders: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneWrapperVirtualTable {
  pub const ADD_COLLIDER_BOX_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper),None:ulong,None:pointer(global::System.Numerics.Vector3),None:pointer(global::System.Numerics.Vector3),None:pointer(global::System.Numerics.Vector3))->pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderBox)";
  pub const ADD_COLLIDER_BOX_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ADD_COLLIDER_CYLINDER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper),None:ulong,None:pointer(global::System.Numerics.Vector3),None:pointer(global::System.Numerics.Vector3),None:pointer(global::System.Numerics.Vector3))->pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderCylinder)";
  pub const ADD_COLLIDER_CYLINDER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ADD_COLLIDER_MESH_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper),None:ulong,None:pointer(byte),None:bool,None:pointer(global::System.Numerics.Vector3),None:pointer(global::System.Numerics.Vector3),None:pointer(global::System.Numerics.Vector3))->pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderMesh)";
  pub const ADD_COLLIDER_MESH_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ADD_COLLIDER_MESH_CYLINDER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper),None:ulong,None:pointer(global::System.Numerics.Vector3),None:pointer(global::System.Numerics.Vector3),None:pointer(global::System.Numerics.Vector3))->pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderMesh)";
  pub const ADD_COLLIDER_MESH_CYLINDER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ADD_COLLIDER_PLANE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper),None:ulong,None:pointer(global::System.Numerics.Vector3),None:pointer(global::System.Numerics.Vector3),None:pointer(global::System.Numerics.Vector3))->pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderPlane)";
  pub const ADD_COLLIDER_PLANE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ADD_COLLIDER_PLANE_TWO_SIDED_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper),None:ulong,None:pointer(global::System.Numerics.Vector3),None:pointer(global::System.Numerics.Vector3),None:pointer(global::System.Numerics.Vector3))->pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderPlane)";
  pub const ADD_COLLIDER_PLANE_TWO_SIDED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ADD_COLLIDER_SPHERE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper),None:ulong,None:pointer(global::System.Numerics.Vector3),None:pointer(global::System.Numerics.Vector3),None:pointer(global::System.Numerics.Vector3))->pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderSphere)";
  pub const ADD_COLLIDER_SPHERE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ADD_COLLIDER_STREAMED_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper),None:ulong,None:pointer(byte),None:bool)->pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed)";
  pub const ADD_COLLIDER_STREAMED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const CLEAR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper))->void";
  pub const CLEAR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Object)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const EXECUTE_FOR_EACH_INTERSECTING_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper),None:pointer(void),None:ulong,None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.RaycastMaterialFilter),None:pointer(global::System.Numerics.Vector3),None:pointer(global::System.Numerics.Vector3),None:float)->bool";
  pub const EXECUTE_FOR_EACH_INTERSECTING_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const FIND_CONTAINING_COLLIDERS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper.ColliderList),None:pointer(global::System.Numerics.Vector3))->bool";
  pub const FIND_CONTAINING_COLLIDERS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const FIND_CONTAINING_COLLIDERS_CHECK_LAYER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper.ColliderList),None:ulong,None:pointer(global::System.Numerics.Vector3))->bool";
  pub const FIND_CONTAINING_COLLIDERS_CHECK_LAYER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const HAS_LOADING_COLLIDERS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper))->bool";
  pub const HAS_LOADING_COLLIDERS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RAYCAST_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.RaycastHit),None:ulong,None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.RaycastParams))->bool";
  pub const RAYCAST_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const REMOVE_COLLIDER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Collider))->void";
  pub const REMOVE_COLLIDER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_STREAMING_SPHERE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper),None:float,None:float,None:float,None:float)->void";
  pub const SET_STREAMING_SPHERE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_COLLIDERS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper))->void";
  pub const UPDATE_COLLIDERS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
