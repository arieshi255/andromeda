// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BattleNpcLayoutInstanceVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: Init"]
  pub init: u64,
  #[doc = "source-name: Deinit"]
  pub deinit: u64,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: SetProperties"]
  pub set_properties: u64,
  #[doc = "source-name: SetLayer"]
  pub set_layer: u64,
  #[doc = "source-name: GetSizeOf"]
  pub get_size_of: u64,
  #[doc = "source-name: GetPrimaryPath"]
  pub get_primary_path: u64,
  pub __pad_1: [u8; 40],
  #[doc = "source-name: GetSphereBounds"]
  pub get_sphere_bounds: u64,
  #[doc = "source-name: GetTranslation"]
  pub get_translation: u64,
  #[doc = "source-name: GetRotation"]
  pub get_rotation: u64,
  #[doc = "source-name: GetScale"]
  pub get_scale: u64,
  #[doc = "source-name: GetTransform"]
  pub get_transform: u64,
  #[doc = "source-name: SetTransform"]
  pub set_transform: u64,
  pub __pad_2: [u8; 16],
  #[doc = "source-name: HavePrimary"]
  pub have_primary: u64,
  #[doc = "source-name: IsPrimaryLoaded"]
  pub is_primary_loaded: u64,
  #[doc = "source-name: GetGraphics"]
  pub get_graphics: u64,
  #[doc = "source-name: GetGraphics2"]
  pub get_graphics2: u64,
  #[doc = "source-name: SetGraphics"]
  pub set_graphics: u64,
  pub __pad_3: [u8; 8],
  #[doc = "source-name: CreatePrimary"]
  pub create_primary: u64,
  #[doc = "source-name: DestroyPrimary"]
  pub destroy_primary: u64,
  #[doc = "source-name: HaveSecondary"]
  pub have_secondary: u64,
  #[doc = "source-name: IsColliderLoaded"]
  pub is_collider_loaded: u64,
  #[doc = "source-name: GetSecondaryPath"]
  pub get_secondary_path: u64,
  #[doc = "source-name: CreateSecondary"]
  pub create_secondary: u64,
  #[doc = "source-name: DestroySecondary"]
  pub destroy_secondary: u64,
  #[doc = "source-name: GetCollider"]
  pub get_collider: u64,
  #[doc = "source-name: GetCollider2"]
  pub get_collider2: u64,
  #[doc = "source-name: IsColliderActive"]
  pub is_collider_active: u64,
  #[doc = "source-name: SetColliderActive"]
  pub set_collider_active: u64,
  #[doc = "source-name: UpdateCollider"]
  pub update_collider: u64,
  pub __pad_4: [u8; 48],
  #[doc = "source-name: GetColor"]
  pub get_color: u64,
  #[doc = "source-name: SetColor"]
  pub set_color: u64,
  pub __pad_5: [u8; 64],
  #[doc = "source-name: WantToBeActive"]
  pub want_to_be_active: u64,
  pub __pad_6: [u8; 16],
  #[doc = "source-name: ApplyStain"]
  pub apply_stain: u64,
  pub __pad_7: [u8; 32],
  #[doc = "source-name: SetActive"]
  pub set_active: u64,
  #[doc = "source-name: GetTranslationImpl"]
  pub get_translation_impl: u64,
  #[doc = "source-name: SetTranslationImpl"]
  pub set_translation_impl: u64,
  #[doc = "source-name: GetRotationImpl"]
  pub get_rotation_impl: u64,
  #[doc = "source-name: SetRotationImpl"]
  pub set_rotation_impl: u64,
  #[doc = "source-name: GetScaleImpl"]
  pub get_scale_impl: u64,
  #[doc = "source-name: SetScaleImpl"]
  pub set_scale_impl: u64,
  #[doc = "source-name: GetTransformImpl"]
  pub get_transform_impl: u64,
  #[doc = "source-name: SetTransformImpl"]
  pub set_transform_impl: u64,
  #[doc = "source-name: GetBoundingSphereImpl"]
  pub get_bounding_sphere_impl: u64,
  #[doc = "source-name: GetAxisAlignedBoundsImpl"]
  pub get_axis_aligned_bounds_impl: u64,
  #[doc = "source-name: GetOrientedBoundsImpl"]
  pub get_oriented_bounds_impl: u64,
  pub __pad_8: [u8; 24],
  #[doc = "source-name: GetQuantizedPosition"]
  pub get_quantized_position: u64,
  #[doc = "source-name: GetBaseId"]
  pub get_base_id: u64,
  #[doc = "source-name: GetNameId"]
  pub get_name_id: u64,
  #[doc = "source-name: GetObjectIndex"]
  pub get_object_index: u64,
  #[doc = "source-name: GetCharacter"]
  pub get_character: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleNpcLayoutInstanceVirtualTable {
  pub const APPLY_STAIN_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.ByteColor))->void";
  pub const APPLY_STAIN_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const CREATE_PRIMARY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance),None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Transform),None:pointer(void))->void";
  pub const CREATE_PRIMARY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const CREATE_SECONDARY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance))->void";
  pub const CREATE_SECONDARY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DEINIT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance))->void";
  pub const DEINIT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DESTROY_PRIMARY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance))->void";
  pub const DESTROY_PRIMARY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DESTROY_SECONDARY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance))->void";
  pub const DESTROY_SECONDARY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_AXIS_ALIGNED_BOUNDS_IMPL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Math.AxisAlignedBounds))->pointer(global::FFXIVClientStructs.FFXIV.Common.Math.AxisAlignedBounds)";
  pub const GET_AXIS_ALIGNED_BOUNDS_IMPL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_BASE_ID_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance))->uint";
  pub const GET_BASE_ID_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_BOUNDING_SPHERE_IMPL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance),None:pointer(global::System.Numerics.Vector4))->pointer(global::System.Numerics.Vector4)";
  pub const GET_BOUNDING_SPHERE_IMPL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_CHARACTER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance))->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.Character)";
  pub const GET_CHARACTER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_COLLIDER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance))->pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Collider)";
  pub const GET_COLLIDER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_COLLIDER2_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance))->pointer(global::FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Collider)";
  pub const GET_COLLIDER2_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_COLOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance),None:pointer(global::System.Numerics.Vector4))->void";
  pub const GET_COLOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_GRAPHICS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance))->pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Object)";
  pub const GET_GRAPHICS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_GRAPHICS2_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance))->pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Object)";
  pub const GET_GRAPHICS2_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_NAME_ID_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance))->uint";
  pub const GET_NAME_ID_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_OBJECT_INDEX_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance))->int";
  pub const GET_OBJECT_INDEX_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ORIENTED_BOUNDS_IMPL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Math.OrientedBounds))->pointer(global::FFXIVClientStructs.FFXIV.Common.Math.OrientedBounds)";
  pub const GET_ORIENTED_BOUNDS_IMPL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_PRIMARY_PATH_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance))->global::InteropGenerator.Runtime.CStringPointer";
  pub const GET_PRIMARY_PATH_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_QUANTIZED_POSITION_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance))->pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.QuantizedCharacterPosition)";
  pub const GET_QUANTIZED_POSITION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ROTATION_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance),None:pointer(global::System.Numerics.Quaternion))->pointer(global::System.Numerics.Quaternion)";
  pub const GET_ROTATION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ROTATION_IMPL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance))->pointer(global::System.Numerics.Quaternion)";
  pub const GET_ROTATION_IMPL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_SCALE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance),None:pointer(global::System.Numerics.Vector3))->pointer(global::System.Numerics.Vector3)";
  pub const GET_SCALE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_SCALE_IMPL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance))->pointer(global::System.Numerics.Vector3)";
  pub const GET_SCALE_IMPL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_SECONDARY_PATH_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance))->global::InteropGenerator.Runtime.CStringPointer";
  pub const GET_SECONDARY_PATH_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_SIZE_OF_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance))->int";
  pub const GET_SIZE_OF_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_SPHERE_BOUNDS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Math.SphereBounds))->pointer(global::FFXIVClientStructs.FFXIV.Common.Math.SphereBounds)";
  pub const GET_SPHERE_BOUNDS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_TRANSFORM_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance),None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Transform))->pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Transform)";
  pub const GET_TRANSFORM_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_TRANSFORM_IMPL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance))->pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Transform)";
  pub const GET_TRANSFORM_IMPL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_TRANSLATION_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance),None:pointer(global::System.Numerics.Vector3))->pointer(global::System.Numerics.Vector3)";
  pub const GET_TRANSLATION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_TRANSLATION_IMPL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance))->pointer(global::System.Numerics.Vector3)";
  pub const GET_TRANSLATION_IMPL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const HAVE_PRIMARY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance))->bool";
  pub const HAVE_PRIMARY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const HAVE_SECONDARY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance))->bool";
  pub const HAVE_SECONDARY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const INIT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance),None:pointer(void),None:pointer(byte))->void";
  pub const INIT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_COLLIDER_ACTIVE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance))->bool";
  pub const IS_COLLIDER_ACTIVE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_COLLIDER_LOADED_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance))->bool";
  pub const IS_COLLIDER_LOADED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_PRIMARY_LOADED_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance))->bool";
  pub const IS_PRIMARY_LOADED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_ACTIVE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance),None:bool)->void";
  pub const SET_ACTIVE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_COLLIDER_ACTIVE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance),None:bool)->void";
  pub const SET_COLLIDER_ACTIVE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_COLOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance),None:pointer(global::System.Numerics.Vector4))->void";
  pub const SET_COLOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_GRAPHICS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Object),None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Transform))->void";
  pub const SET_GRAPHICS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_LAYER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance),None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.LayerManager))->void";
  pub const SET_LAYER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_PROPERTIES_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance),None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.FileLayerGroupInstance))->void";
  pub const SET_PROPERTIES_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_ROTATION_IMPL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance),None:pointer(global::System.Numerics.Quaternion))->void";
  pub const SET_ROTATION_IMPL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_SCALE_IMPL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance),None:pointer(global::System.Numerics.Vector3))->void";
  pub const SET_SCALE_IMPL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_TRANSFORM_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance),None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Transform))->void";
  pub const SET_TRANSFORM_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_TRANSFORM_IMPL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance),None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Transform))->void";
  pub const SET_TRANSFORM_IMPL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_TRANSLATION_IMPL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance),None:pointer(global::System.Numerics.Vector3))->void";
  pub const SET_TRANSLATION_IMPL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_COLLIDER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance))->void";
  pub const UPDATE_COLLIDER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const WANT_TO_BE_ACTIVE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.BattleNpcLayoutInstance))->bool";
  pub const WANT_TO_BE_ACTIVE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
