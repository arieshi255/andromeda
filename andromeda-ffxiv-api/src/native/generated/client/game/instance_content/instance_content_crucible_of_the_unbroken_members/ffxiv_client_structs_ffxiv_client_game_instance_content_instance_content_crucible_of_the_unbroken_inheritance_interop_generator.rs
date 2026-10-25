// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InstanceContentCrucibleOfTheUnbrokenVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  pub __pad_0: [u8; 56],
  #[doc = "source-name: ResetState"]
  pub reset_state: u64,
  pub __pad_1: [u8; 88],
  #[doc = "source-name: ProcessEnterTerritory"]
  pub process_enter_territory: u64,
  pub __pad_2: [u8; 32],
  #[doc = "source-name: ProcessUIEvent"]
  pub process_ui_event: u64,
  pub __pad_3: [u8; 16],
  #[doc = "source-name: EnterEvent"]
  pub enter_event: u64,
  pub __pad_4: [u8; 88],
  #[doc = "source-name: ProcessYield"]
  pub process_yield: u64,
  pub __pad_5: [u8; 88],
  #[doc = "source-name: ProcessEventSceneTask"]
  pub process_event_scene_task: u64,
  pub __pad_6: [u8; 40],
  #[doc = "source-name: EndEvent"]
  pub end_event: u64,
  #[doc = "source-name: ProcessFormatStringCallback"]
  pub process_format_string_callback: u64,
  #[doc = "source-name: ProcessActionTimelineCallback"]
  pub process_action_timeline_callback: u64,
  #[doc = "source-name: ProcessDirectorUpdate"]
  pub process_director_update: u64,
  #[doc = "source-name: ProcessEventSpecificDirectorUpdate"]
  pub process_event_specific_director_update: u64,
  pub __pad_7: [u8; 56],
  #[doc = "source-name: CancelByPlayerMovement"]
  pub cancel_by_player_movement: u64,
  pub __pad_8: [u8; 144],
  #[doc = "source-name: HandleStartOrEndCommand"]
  pub handle_start_or_end_command: u64,
  #[doc = "source-name: HandleMenuResult"]
  pub handle_menu_result: u64,
  pub __pad_9: [u8; 544],
  #[doc = "source-name: CancelInteraction"]
  pub cancel_interaction: u64,
  pub __pad_10: [u8; 360],
  #[doc = "source-name: GetTitle"]
  pub get_title: u64,
  pub __pad_11: [u8; 8],
  #[doc = "source-name: GetEventId"]
  pub get_event_id: u64,
  pub __pad_12: [u8; 8],
  #[doc = "source-name: GetNameplateIconForObject"]
  pub get_nameplate_icon_for_object: u64,
  pub __pad_13: [u8; 24],
  #[doc = "source-name: IsActive"]
  pub is_active: u64,
  pub __pad_14: [u8; 24],
  #[doc = "source-name: UpdateTargetableStatus"]
  pub update_targetable_status: u64,
  pub __pad_15: [u8; 256],
  #[doc = "source-name: ShouldDismissOrnament"]
  pub should_dismiss_ornament: u64,
  pub __pad_16: [u8; 16],
  #[doc = "source-name: UpdateSharedTimelineState"]
  pub update_shared_timeline_state: u64,
  #[doc = "source-name: UpdateTimelinesByBitmask"]
  pub update_timelines_by_bitmask: u64,
  pub __pad_17: [u8; 24],
  #[doc = "source-name: GetDescription"]
  pub get_description: u64,
  #[doc = "source-name: GetReliefText"]
  pub get_relief_text: u64,
  #[doc = "source-name: GetTimeRemaining"]
  pub get_time_remaining: u64,
  #[doc = "source-name: HasTimer"]
  pub has_timer: u64,
  pub __pad_18: [u8; 8],
  #[doc = "source-name: GetEventItemId"]
  pub get_event_item_id: u64,
  pub __pad_19: [u8; 16],
  #[doc = "source-name: GetDirectorTodos"]
  pub get_director_todos: u64,
  #[doc = "source-name: GetMassivePcContentTodos"]
  pub get_massive_pc_content_todos: u64,
  pub __pad_20: [u8; 16],
  #[doc = "source-name: GetRecommendedLevel"]
  pub get_recommended_level: u64,
  pub __pad_21: [u8; 56],
  #[doc = "source-name: PopulateMapMarkers"]
  pub populate_map_markers: u64,
  pub __pad_22: [u8; 200],
  #[doc = "source-name: GetCurrentLevel"]
  pub get_current_level: u64,
  #[doc = "source-name: GetMaxLevel"]
  pub get_max_level: u64,
  pub __pad_23: [u8; 152],
  #[doc = "source-name: ProcessDirectorSpecificDirectorUpdate"]
  pub process_director_specific_director_update: u64,
  pub __pad_24: [u8; 24],
  #[doc = "source-name: GetContentTimeMax"]
  pub get_content_time_max: u64,
  pub __pad_25: [u8; 192],
  #[doc = "source-name: GetInstanceContentText"]
  pub get_instance_content_text: u64,
  pub __pad_26: [u8; 200],
  #[doc = "source-name: DispatchContentSpecificDirectorUpdate"]
  pub dispatch_content_specific_director_update: u64,
  #[doc = "source-name: ProcessContentSpecificDirectorUpdate"]
  pub process_content_specific_director_update: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentCrucibleOfTheUnbrokenVirtualTable {
  pub const CANCEL_BY_PLAYER_MOVEMENT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken),None:bool,None:bool)->void";
  pub const CANCEL_BY_PLAYER_MOVEMENT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const CANCEL_INTERACTION_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken))->void";
  pub const CANCEL_INTERACTION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DISPATCH_CONTENT_SPECIFIC_DIRECTOR_UPDATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken),None:uint,None:pointer(uint))->void";
  pub const DISPATCH_CONTENT_SPECIFIC_DIRECTOR_UPDATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const END_EVENT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken),None:bool,None:uint,None:uint)->void";
  pub const END_EVENT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ENTER_EVENT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject),None:byte)->void";
  pub const ENTER_EVENT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_CONTENT_TIME_MAX_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken))->uint";
  pub const GET_CONTENT_TIME_MAX_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_CURRENT_LEVEL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken))->uint";
  pub const GET_CURRENT_LEVEL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_DESCRIPTION_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String))->void";
  pub const GET_DESCRIPTION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_DIRECTOR_TODOS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken))->pointer(global::FFXIVClientStructs.STD.StdVector<global::FFXIVClientStructs.FFXIV.Client.Game.Event.DirectorTodo>)";
  pub const GET_DIRECTOR_TODOS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_EVENT_ID_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken))->global::FFXIVClientStructs.FFXIV.Client.Game.Event.EventId";
  pub const GET_EVENT_ID_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_EVENT_ITEM_ID_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken))->uint";
  pub const GET_EVENT_ITEM_ID_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_INSTANCE_CONTENT_TEXT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken),None:uint)->pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String)";
  pub const GET_INSTANCE_CONTENT_TEXT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_MASSIVE_PC_CONTENT_TODOS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken),None:int)->pointer(global::FFXIVClientStructs.STD.StdVector<global::FFXIVClientStructs.FFXIV.Client.Game.Event.MassivePcContentTodo>)";
  pub const GET_MASSIVE_PC_CONTENT_TODOS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_MAX_LEVEL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken))->uint";
  pub const GET_MAX_LEVEL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_NAMEPLATE_ICON_FOR_OBJECT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject))->uint";
  pub const GET_NAMEPLATE_ICON_FOR_OBJECT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_RECOMMENDED_LEVEL_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken))->int";
  pub const GET_RECOMMENDED_LEVEL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_RELIEF_TEXT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String))->void";
  pub const GET_RELIEF_TEXT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_TIME_REMAINING_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken),None:int)->int";
  pub const GET_TIME_REMAINING_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_TITLE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String))->void";
  pub const GET_TITLE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const HANDLE_MENU_RESULT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken),None:int,None:int)->void";
  pub const HANDLE_MENU_RESULT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const HANDLE_START_OR_END_COMMAND_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken),None:uint)->void";
  pub const HANDLE_START_OR_END_COMMAND_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const HAS_TIMER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken))->bool";
  pub const HAS_TIMER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_ACTIVE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject))->bool";
  pub const IS_ACTIVE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const POPULATE_MAP_MARKERS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken),None:ushort,None:pointer(global::FFXIVClientStructs.STD.StdVector<global::FFXIVClientStructs.FFXIV.Client.Game.UI.MapMarkerData>))->void";
  pub const POPULATE_MAP_MARKERS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const PROCESS_ACTION_TIMELINE_CALLBACK_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Character.Character),None:ushort,None:ulong)->void";
  pub const PROCESS_ACTION_TIMELINE_CALLBACK_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const PROCESS_CONTENT_SPECIFIC_DIRECTOR_UPDATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken),None:uint,None:uint,None:uint,None:uint,None:uint)->void";
  pub const PROCESS_CONTENT_SPECIFIC_DIRECTOR_UPDATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const PROCESS_DIRECTOR_SPECIFIC_DIRECTOR_UPDATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken),None:uint,None:pointer(uint))->void";
  pub const PROCESS_DIRECTOR_SPECIFIC_DIRECTOR_UPDATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const PROCESS_DIRECTOR_UPDATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken),None:pointer(uint))->void";
  pub const PROCESS_DIRECTOR_UPDATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const PROCESS_ENTER_TERRITORY_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken),None:ushort)->void";
  pub const PROCESS_ENTER_TERRITORY_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const PROCESS_EVENT_SCENE_TASK_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken),None:uint)->bool";
  pub const PROCESS_EVENT_SCENE_TASK_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const PROCESS_EVENT_SPECIFIC_DIRECTOR_UPDATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken),None:uint,None:uint,None:uint,None:uint,None:uint)->void";
  pub const PROCESS_EVENT_SPECIFIC_DIRECTOR_UPDATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const PROCESS_FORMAT_STRING_CALLBACK_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken),None:bool,None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String),None:ulong)->void";
  pub const PROCESS_FORMAT_STRING_CALLBACK_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const PROCESS_UI_EVENT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken),None:global::FFXIVClientStructs.FFXIV.Client.Game.Event.UIEventType)->void";
  pub const PROCESS_UI_EVENT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const PROCESS_YIELD_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken),None:short,None:byte,None:pointer(int),None:byte)->void";
  pub const PROCESS_YIELD_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RESET_STATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject))->void";
  pub const RESET_STATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SHOULD_DISMISS_ORNAMENT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken))->bool";
  pub const SHOULD_DISMISS_ORNAMENT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_SHARED_TIMELINE_STATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject),None:ushort,None:ushort,None:ulong)->void";
  pub const UPDATE_SHARED_TIMELINE_STATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_TARGETABLE_STATUS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken))->void";
  pub const UPDATE_TARGETABLE_STATUS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_TIMELINES_BY_BITMASK_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject),None:uint,None:uint,None:ulong)->void";
  pub const UPDATE_TIMELINES_BY_BITMASK_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
