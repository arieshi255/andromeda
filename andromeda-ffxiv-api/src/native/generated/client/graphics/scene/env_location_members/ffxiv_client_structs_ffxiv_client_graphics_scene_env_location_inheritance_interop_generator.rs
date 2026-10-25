// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EnvLocationVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: CleanupRender"]
  pub cleanup_render: u64,
  #[doc = "source-name: GetObjectType"]
  pub get_object_type: u64,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: UpdateRender"]
  pub update_render: u64,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: UpdateCulling"]
  pub update_culling: u64,
  #[doc = "source-name: UpdateTransforms"]
  pub update_transforms: u64,
  pub __pad_2: [u8; 24],
  #[doc = "source-name: UpdateMaterials"]
  pub update_materials: u64,
  #[doc = "source-name: ComputeSphereBounds"]
  pub compute_sphere_bounds: u64,
  #[doc = "source-name: ComputeAxisAlignedBounds"]
  pub compute_axis_aligned_bounds: u64,
  #[doc = "source-name: ComputeOrientedBounds"]
  pub compute_oriented_bounds: u64,
  #[doc = "source-name: HitTestBounds"]
  pub hit_test_bounds: u64,
  #[doc = "source-name: HitTestBoundsNoOutput"]
  pub hit_test_bounds_no_output: u64,
  #[doc = "source-name: GetAttachBoneWorldTransform"]
  pub get_attach_bone_world_transform: u64,
  #[doc = "source-name: GetAttachBoneWorldLocation"]
  pub get_attach_bone_world_location: u64,
  #[doc = "source-name: GetAttachBoneLocalLocation"]
  pub get_attach_bone_local_location: u64,
  pub __pad_3: [u8; 8],
  #[doc = "source-name: HasAttachBone"]
  pub has_attach_bone: u64,
  pub __pad_4: [u8; 32],
  #[doc = "source-name: SetTransparency"]
  pub set_transparency: u64,
  #[doc = "source-name: GetTransparency"]
  pub get_transparency: u64,
  #[doc = "source-name: SetTargetStatus"]
  pub set_target_status: u64,
  #[doc = "source-name: GetTargetStatus"]
  pub get_target_status: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnvLocationVirtualTable {
  pub const CLEANUP_RENDER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.EnvLocation))->void";
  pub const CLEANUP_RENDER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const COMPUTE_AXIS_ALIGNED_BOUNDS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.EnvLocation),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Math.AxisAlignedBounds))->pointer(global::FFXIVClientStructs.FFXIV.Common.Math.AxisAlignedBounds)";
  pub const COMPUTE_AXIS_ALIGNED_BOUNDS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const COMPUTE_ORIENTED_BOUNDS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.EnvLocation),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Math.OrientedBounds))->pointer(global::FFXIVClientStructs.FFXIV.Common.Math.OrientedBounds)";
  pub const COMPUTE_ORIENTED_BOUNDS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const COMPUTE_SPHERE_BOUNDS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.EnvLocation),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Math.SphereBounds))->pointer(global::FFXIVClientStructs.FFXIV.Common.Math.SphereBounds)";
  pub const COMPUTE_SPHERE_BOUNDS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.EnvLocation),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Object)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ATTACH_BONE_LOCAL_LOCATION_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.EnvLocation),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Math.Vector3),None:int)->pointer(global::FFXIVClientStructs.FFXIV.Common.Math.Vector3)";
  pub const GET_ATTACH_BONE_LOCAL_LOCATION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ATTACH_BONE_WORLD_LOCATION_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.EnvLocation),None:int)->pointer(global::FFXIVClientStructs.FFXIV.Common.Math.Vector3)";
  pub const GET_ATTACH_BONE_WORLD_LOCATION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ATTACH_BONE_WORLD_TRANSFORM_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.EnvLocation),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Math.Matrix4x4),None:int)->pointer(global::FFXIVClientStructs.FFXIV.Common.Math.Matrix4x4)";
  pub const GET_ATTACH_BONE_WORLD_TRANSFORM_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_OBJECT_TYPE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.EnvLocation))->global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.ObjectType";
  pub const GET_OBJECT_TYPE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_TARGET_STATUS_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.EnvLocation))->int";
  pub const GET_TARGET_STATUS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_TRANSPARENCY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.EnvLocation))->float";
  pub const GET_TRANSPARENCY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const HAS_ATTACH_BONE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.EnvLocation),None:int)->bool";
  pub const HAS_ATTACH_BONE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const HIT_TEST_BOUNDS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.EnvLocation),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Ray),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Math.Vector3))->bool";
  pub const HIT_TEST_BOUNDS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const HIT_TEST_BOUNDS_NO_OUTPUT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.EnvLocation),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Ray))->bool";
  pub const HIT_TEST_BOUNDS_NO_OUTPUT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_TARGET_STATUS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.EnvLocation),None:int)->void";
  pub const SET_TARGET_STATUS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_TRANSPARENCY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.EnvLocation),None:float)->void";
  pub const SET_TRANSPARENCY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_CULLING_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.EnvLocation))->void";
  pub const UPDATE_CULLING_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_MATERIALS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.EnvLocation))->void";
  pub const UPDATE_MATERIALS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_RENDER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.EnvLocation))->void";
  pub const UPDATE_RENDER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_TRANSFORMS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.EnvLocation),None:bool)->void";
  pub const UPDATE_TRANSFORMS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
