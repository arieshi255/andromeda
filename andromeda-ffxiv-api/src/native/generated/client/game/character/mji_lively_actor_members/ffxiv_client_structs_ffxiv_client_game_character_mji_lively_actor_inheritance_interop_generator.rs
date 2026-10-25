// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MJILivelyActorVirtualTable {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: GetGameObjectId"]
  pub get_game_object_id: u64,
  #[doc = "source-name: GetObjectKind"]
  pub get_object_kind: u64,
  #[doc = "source-name: GetObjectType"]
  pub get_object_type: u64,
  #[doc = "source-name: GetIsTargetable"]
  pub get_is_targetable: u64,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: GetName"]
  pub get_name: u64,
  #[doc = "source-name: GetRadius"]
  pub get_radius: u64,
  #[doc = "source-name: GetHeight"]
  pub get_height: u64,
  pub __pad_2: [u8; 16],
  #[doc = "source-name: GetSex"]
  pub get_sex: u64,
  #[doc = "source-name: EnableDraw"]
  pub enable_draw: u64,
  #[doc = "source-name: DisableDraw"]
  pub disable_draw: u64,
  #[doc = "source-name: UpdateNextDistanceAndTargetStatus"]
  pub update_next_distance_and_target_status: u64,
  #[doc = "source-name: SetTargetStatus"]
  pub set_target_status: u64,
  #[doc = "source-name: SetDistance"]
  pub set_distance: u64,
  #[doc = "source-name: SetDrawObject"]
  pub set_draw_object: u64,
  pub __pad_3: [u8; 16],
  #[doc = "source-name: PlayTimeline"]
  pub play_timeline: u64,
  #[doc = "source-name: StopTimeline"]
  pub stop_timeline: u64,
  #[doc = "source-name: IsTimelinePlaying"]
  pub is_timeline_playing: u64,
  #[doc = "source-name: GetDrawObject"]
  pub get_draw_object: u64,
  #[doc = "source-name: GetCharacterBase"]
  pub get_character_base: u64,
  pub __pad_4: [u8; 8],
  #[doc = "source-name: Highlight"]
  pub highlight: u64,
  pub __pad_5: [u8; 24],
  #[doc = "source-name: GetEventHandlersImpl"]
  pub get_event_handlers_impl: u64,
  pub __pad_6: [u8; 24],
  #[doc = "source-name: SetReadyToDraw"]
  pub set_ready_to_draw: u64,
  pub __pad_7: [u8; 8],
  #[doc = "source-name: Update"]
  pub update: u64,
  pub __pad_8: [u8; 80],
  #[doc = "source-name: GetCenterPosition"]
  pub get_center_position: u64,
  #[doc = "source-name: GetNameId"]
  pub get_name_id: u64,
  #[doc = "source-name: UpdateSharedTimelineState"]
  pub update_shared_timeline_state: u64,
  pub __pad_9: [u8; 32],
  #[doc = "source-name: GetTargetType"]
  pub get_target_type: u64,
  #[doc = "source-name: PositionModified"]
  pub position_modified: u64,
  #[doc = "source-name: RotationModified"]
  pub rotation_modified: u64,
  pub __pad_10: [u8; 8],
  #[doc = "source-name: IsDead"]
  pub is_dead: u64,
  #[doc = "source-name: IsNotMounted"]
  pub is_not_mounted: u64,
  #[doc = "source-name: Terminate"]
  pub terminate: u64,
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: IsCharacter"]
  pub is_character: u64,
  pub __pad_11: [u8; 48],
  #[doc = "source-name: OnInitialize"]
  pub on_initialize: u64,
  #[doc = "source-name: IntersectsRay"]
  pub intersects_ray: u64,
  pub __pad_12: [u8; 56],
  #[doc = "source-name: GetStatusManager"]
  pub get_status_manager: u64,
  #[doc = "source-name: GetStatusManager2"]
  pub get_status_manager2: u64,
  #[doc = "source-name: GetCastInfo"]
  pub get_cast_info: u64,
  #[doc = "source-name: GetCastInfo2"]
  pub get_cast_info2: u64,
  #[doc = "source-name: GetActionEffectHandler"]
  pub get_action_effect_handler: u64,
  #[doc = "source-name: GetScreenLogManager"]
  pub get_screen_log_manager: u64,
  #[doc = "source-name: GetForayInfo"]
  pub get_foray_info: u64,
  #[doc = "source-name: GetForayInfo2"]
  pub get_foray_info2: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJILivelyActorVirtualTable {
  pub const DISABLE_DRAW_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->void";
  pub const DISABLE_DRAW_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ENABLE_DRAW_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->void";
  pub const ENABLE_DRAW_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ACTION_EFFECT_HANDLER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.ActionEffectHandler)";
  pub const GET_ACTION_EFFECT_HANDLER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_CAST_INFO_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.CastInfo)";
  pub const GET_CAST_INFO_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_CAST_INFO2_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.CastInfo)";
  pub const GET_CAST_INFO2_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_CENTER_POSITION_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Math.Vector3))->void";
  pub const GET_CENTER_POSITION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_CHARACTER_BASE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase)";
  pub const GET_CHARACTER_BASE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_DRAW_OBJECT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.DrawObject)";
  pub const GET_DRAW_OBJECT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_EVENT_HANDLERS_IMPL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor),None:pointer(pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler)))->int";
  pub const GET_EVENT_HANDLERS_IMPL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_FORAY_INFO_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.ForayInfo)";
  pub const GET_FORAY_INFO_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_FORAY_INFO2_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.ForayInfo)";
  pub const GET_FORAY_INFO2_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_GAME_OBJECT_ID_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->global::FFXIVClientStructs.FFXIV.Client.Game.Object.GameObjectId";
  pub const GET_GAME_OBJECT_ID_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_HEIGHT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->float";
  pub const GET_HEIGHT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_IS_TARGETABLE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->bool";
  pub const GET_IS_TARGETABLE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_NAME_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->global::InteropGenerator.Runtime.CStringPointer";
  pub const GET_NAME_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_NAME_ID_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->uint";
  pub const GET_NAME_ID_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_OBJECT_KIND_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->global::FFXIVClientStructs.FFXIV.Client.Game.Object.ObjectKind";
  pub const GET_OBJECT_KIND_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_OBJECT_TYPE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->global::FFXIVClientStructs.FFXIV.Client.Game.Object.ObjectType";
  pub const GET_OBJECT_TYPE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_RADIUS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor),None:bool)->float";
  pub const GET_RADIUS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_SCREEN_LOG_MANAGER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->pointer(global::FFXIVClientStructs.STD.StdDeque<global::FFXIVClientStructs.FFXIV.Client.UI.Misc.ScreenLogEntry>)";
  pub const GET_SCREEN_LOG_MANAGER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_SEX_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->byte";
  pub const GET_SEX_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_STATUS_MANAGER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.StatusManager)";
  pub const GET_STATUS_MANAGER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_STATUS_MANAGER2_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.StatusManager)";
  pub const GET_STATUS_MANAGER2_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_TARGET_TYPE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->global::FFXIVClientStructs.FFXIV.Client.Game.Object.TargetType";
  pub const GET_TARGET_TYPE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const HIGHLIGHT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor),None:global::FFXIVClientStructs.FFXIV.Client.Game.Object.ObjectHighlightColor,None:bool)->void";
  pub const HIGHLIGHT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const INTERSECTS_RAY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Ray),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Math.Vector3),None:pointer(bool))->bool";
  pub const INTERSECTS_RAY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_CHARACTER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->bool";
  pub const IS_CHARACTER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_DEAD_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->bool";
  pub const IS_DEAD_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_NOT_MOUNTED_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->bool";
  pub const IS_NOT_MOUNTED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_TIMELINE_PLAYING_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor),None:uint)->bool";
  pub const IS_TIMELINE_PLAYING_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ON_INITIALIZE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->void";
  pub const ON_INITIALIZE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const PLAY_TIMELINE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor),None:uint,None:uint)->bool";
  pub const PLAY_TIMELINE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const POSITION_MODIFIED_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->void";
  pub const POSITION_MODIFIED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ROTATION_MODIFIED_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->void";
  pub const ROTATION_MODIFIED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_DISTANCE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor),None:byte)->void";
  pub const SET_DISTANCE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_DRAW_OBJECT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Scene.DrawObject))->void";
  pub const SET_DRAW_OBJECT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_READY_TO_DRAW_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->void";
  pub const SET_READY_TO_DRAW_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_TARGET_STATUS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor),None:byte)->void";
  pub const SET_TARGET_STATUS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const STOP_TIMELINE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor),None:uint)->bool";
  pub const STOP_TIMELINE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const TERMINATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->void";
  pub const TERMINATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->void";
  pub const UPDATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_NEXT_DISTANCE_AND_TARGET_STATUS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor))->void";
  pub const UPDATE_NEXT_DISTANCE_AND_TARGET_STATUS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_SHARED_TIMELINE_STATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.MJILivelyActor),None:ushort,None:ushort)->void";
  pub const UPDATE_SHARED_TIMELINE_STATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
