// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CharacterBaseVirtualTable {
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
  pub get_target_status: u64,
  pub __pad_5: [u8; 160],
  #[doc = "source-name: GetModelType"]
  pub get_model_type: u64,
  pub __pad_6: [u8; 40],
  #[doc = "source-name: LoadSlot"]
  pub load_slot: u64,
  pub __pad_7: [u8; 48],
  #[doc = "source-name: OnRenderModel"]
  pub on_render_model: u64,
  #[doc = "source-name: OnRenderMaterial"]
  pub on_render_material: u64,
  pub __pad_8: [u8; 32],
  #[doc = "source-name: SetEquipmentSlotModel"]
  pub set_equipment_slot_model: u64,
  #[doc = "source-name: SetGlassesSlotModel"]
  pub set_glasses_slot_model: u64,
  #[doc = "source-name: GetEquipmentSlotModel"]
  pub get_equipment_slot_model: u64,
  #[doc = "source-name: GetGlassesSlotModel"]
  pub get_glasses_slot_model: u64,
  pub __pad_9: [u8; 16],
  #[doc = "source-name: ResolveRootPath"]
  pub resolve_root_path: u64,
  #[doc = "source-name: ResolveSklbPath"]
  pub resolve_sklb_path: u64,
  #[doc = "source-name: ResolveMdlPath"]
  pub resolve_mdl_path: u64,
  #[doc = "source-name: ResolveSkpPath"]
  pub resolve_skp_path: u64,
  #[doc = "source-name: ResolvePhybPath"]
  pub resolve_phyb_path: u64,
  #[doc = "source-name: ResolveKdbPath"]
  pub resolve_kdb_path: u64,
  pub __pad_10: [u8; 8],
  #[doc = "source-name: ResolveBnmBPath"]
  pub resolve_bnm_b_path: u64,
  pub __pad_11: [u8; 8],
  #[doc = "source-name: ResolvePapPath"]
  pub resolve_pap_path: u64,
  #[doc = "source-name: ResolveTmbPath"]
  pub resolve_tmb_path: u64,
  pub __pad_12: [u8; 8],
  #[doc = "source-name: ResolveMaterialPapPath"]
  pub resolve_material_pap_path: u64,
  pub __pad_13: [u8; 8],
  #[doc = "source-name: ResolveImcPath"]
  pub resolve_imc_path: u64,
  #[doc = "source-name: ResolveMtrlPath"]
  pub resolve_mtrl_path: u64,
  #[doc = "source-name: ResolveSkinMtrlPath"]
  pub resolve_skin_mtrl_path: u64,
  #[doc = "source-name: ResolveDecalPath"]
  pub resolve_decal_path: u64,
  #[doc = "source-name: ResolveVfxPath"]
  pub resolve_vfx_path: u64,
  #[doc = "source-name: ResolveEidPath"]
  pub resolve_eid_path: u64,
  #[doc = "source-name: GetDyeForSlot"]
  pub get_dye_for_slot: u64,
  pub __pad_14: [u8; 40],
  #[doc = "source-name: CreateDeformer"]
  pub create_deformer: u64,
  #[doc = "source-name: CreateRenderModel"]
  pub create_render_model: u64,
  pub __pad_15: [u8; 40],
  #[doc = "source-name: IsFreeCompanyCrestVisibleOnSlot"]
  pub is_free_company_crest_visible_on_slot: u64,
  #[doc = "source-name: SetFreeCompanyCrestVisibleOnSlot"]
  pub set_free_company_crest_visible_on_slot: u64,
  #[doc = "source-name: SetFreeCompanyCrest"]
  pub set_free_company_crest: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBaseVirtualTable {
  pub const CLEANUP_RENDER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase))->void";
  pub const CLEANUP_RENDER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const COMPUTE_AXIS_ALIGNED_BOUNDS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Math.AxisAlignedBounds))->pointer(global::FFXIVClientStructs.FFXIV.Common.Math.AxisAlignedBounds)";
  pub const COMPUTE_AXIS_ALIGNED_BOUNDS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const COMPUTE_ORIENTED_BOUNDS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Math.OrientedBounds))->pointer(global::FFXIVClientStructs.FFXIV.Common.Math.OrientedBounds)";
  pub const COMPUTE_ORIENTED_BOUNDS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const COMPUTE_SPHERE_BOUNDS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Math.SphereBounds))->pointer(global::FFXIVClientStructs.FFXIV.Common.Math.SphereBounds)";
  pub const COMPUTE_SPHERE_BOUNDS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const CREATE_DEFORMER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:uint)->nint";
  pub const CREATE_DEFORMER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const CREATE_RENDER_MODEL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.ModelResourceHandle),None:nint)->pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Render.Model)";
  pub const CREATE_RENDER_MODEL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Object)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ATTACH_BONE_LOCAL_LOCATION_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Math.Vector3),None:int)->pointer(global::FFXIVClientStructs.FFXIV.Common.Math.Vector3)";
  pub const GET_ATTACH_BONE_LOCAL_LOCATION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ATTACH_BONE_WORLD_LOCATION_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:int)->pointer(global::FFXIVClientStructs.FFXIV.Common.Math.Vector3)";
  pub const GET_ATTACH_BONE_WORLD_LOCATION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ATTACH_BONE_WORLD_TRANSFORM_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Math.Matrix4x4),None:int)->pointer(global::FFXIVClientStructs.FFXIV.Common.Math.Matrix4x4)";
  pub const GET_ATTACH_BONE_WORLD_TRANSFORM_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_DYE_FOR_SLOT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:uint,None:uint)->byte";
  pub const GET_DYE_FOR_SLOT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_EQUIPMENT_SLOT_MODEL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.EquipmentModelId),None:uint)->void";
  pub const GET_EQUIPMENT_SLOT_MODEL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_GLASSES_SLOT_MODEL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.EquipmentModelId),None:uint)->void";
  pub const GET_GLASSES_SLOT_MODEL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_MODEL_TYPE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase))->global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase.ModelType";
  pub const GET_MODEL_TYPE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_OBJECT_TYPE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase))->global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.ObjectType";
  pub const GET_OBJECT_TYPE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_TARGET_STATUS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase))->int";
  pub const GET_TARGET_STATUS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_TRANSPARENCY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase))->float";
  pub const GET_TRANSPARENCY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const HAS_ATTACH_BONE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:int)->bool";
  pub const HAS_ATTACH_BONE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const HIT_TEST_BOUNDS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Ray),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Math.Vector3))->bool";
  pub const HIT_TEST_BOUNDS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const HIT_TEST_BOUNDS_NO_OUTPUT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Ray))->bool";
  pub const HIT_TEST_BOUNDS_NO_OUTPUT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_FREE_COMPANY_CREST_VISIBLE_ON_SLOT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:byte)->bool";
  pub const IS_FREE_COMPANY_CREST_VISIBLE_ON_SLOT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const LOAD_SLOT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:uint)->void";
  pub const LOAD_SLOT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ON_RENDER_MATERIAL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Render.ModelRenderer.OnRenderMaterialParams))->void";
  pub const ON_RENDER_MATERIAL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ON_RENDER_MODEL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Render.Model))->void";
  pub const ON_RENDER_MODEL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESOLVE_BNM_B_PATH_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:pointer(byte),None:nuint,None:uint)->global::InteropGenerator.Runtime.CStringPointer";
  pub const RESOLVE_BNM_B_PATH_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESOLVE_DECAL_PATH_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:pointer(byte),None:nuint,None:uint)->global::InteropGenerator.Runtime.CStringPointer";
  pub const RESOLVE_DECAL_PATH_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESOLVE_EID_PATH_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:pointer(byte),None:nuint)->global::InteropGenerator.Runtime.CStringPointer";
  pub const RESOLVE_EID_PATH_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESOLVE_IMC_PATH_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:pointer(byte),None:nuint,None:uint)->global::InteropGenerator.Runtime.CStringPointer";
  pub const RESOLVE_IMC_PATH_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESOLVE_KDB_PATH_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:pointer(byte),None:nuint,None:uint)->global::InteropGenerator.Runtime.CStringPointer";
  pub const RESOLVE_KDB_PATH_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESOLVE_MATERIAL_PAP_PATH_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:pointer(byte),None:nuint,None:uint,None:uint)->global::InteropGenerator.Runtime.CStringPointer";
  pub const RESOLVE_MATERIAL_PAP_PATH_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESOLVE_MDL_PATH_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:pointer(byte),None:nuint,None:uint)->global::InteropGenerator.Runtime.CStringPointer";
  pub const RESOLVE_MDL_PATH_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESOLVE_MTRL_PATH_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:pointer(byte),None:nuint,None:uint,None:pointer(byte))->global::InteropGenerator.Runtime.CStringPointer";
  pub const RESOLVE_MTRL_PATH_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESOLVE_PAP_PATH_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:pointer(byte),None:nuint,None:uint,None:pointer(byte))->global::InteropGenerator.Runtime.CStringPointer";
  pub const RESOLVE_PAP_PATH_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESOLVE_PHYB_PATH_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:pointer(byte),None:nuint,None:uint)->global::InteropGenerator.Runtime.CStringPointer";
  pub const RESOLVE_PHYB_PATH_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESOLVE_ROOT_PATH_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:pointer(byte),None:nuint)->global::InteropGenerator.Runtime.CStringPointer";
  pub const RESOLVE_ROOT_PATH_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESOLVE_SKIN_MTRL_PATH_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:pointer(byte),None:nuint,None:uint)->global::InteropGenerator.Runtime.CStringPointer";
  pub const RESOLVE_SKIN_MTRL_PATH_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESOLVE_SKLB_PATH_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:pointer(byte),None:nuint,None:uint)->global::InteropGenerator.Runtime.CStringPointer";
  pub const RESOLVE_SKLB_PATH_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESOLVE_SKP_PATH_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:pointer(byte),None:nuint,None:uint)->global::InteropGenerator.Runtime.CStringPointer";
  pub const RESOLVE_SKP_PATH_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESOLVE_TMB_PATH_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:pointer(byte),None:nuint,None:pointer(byte))->global::InteropGenerator.Runtime.CStringPointer";
  pub const RESOLVE_TMB_PATH_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESOLVE_VFX_PATH_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:pointer(byte),None:nuint,None:uint,None:pointer(uint))->global::InteropGenerator.Runtime.CStringPointer";
  pub const RESOLVE_VFX_PATH_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_EQUIPMENT_SLOT_MODEL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:uint,None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.EquipmentModelId))->bool";
  pub const SET_EQUIPMENT_SLOT_MODEL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_FREE_COMPANY_CREST_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Texture))->void";
  pub const SET_FREE_COMPANY_CREST_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_FREE_COMPANY_CREST_VISIBLE_ON_SLOT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:byte,None:bool)->void";
  pub const SET_FREE_COMPANY_CREST_VISIBLE_ON_SLOT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_GLASSES_SLOT_MODEL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:uint,None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.EquipmentModelId))->bool";
  pub const SET_GLASSES_SLOT_MODEL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_TARGET_STATUS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:int)->void";
  pub const SET_TARGET_STATUS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_TRANSPARENCY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:float)->void";
  pub const SET_TRANSPARENCY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_CULLING_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase))->void";
  pub const UPDATE_CULLING_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_MATERIALS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase))->void";
  pub const UPDATE_MATERIALS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_RENDER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase))->void";
  pub const UPDATE_RENDER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_TRANSFORMS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase),None:bool)->void";
  pub const UPDATE_TRANSFORMS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
