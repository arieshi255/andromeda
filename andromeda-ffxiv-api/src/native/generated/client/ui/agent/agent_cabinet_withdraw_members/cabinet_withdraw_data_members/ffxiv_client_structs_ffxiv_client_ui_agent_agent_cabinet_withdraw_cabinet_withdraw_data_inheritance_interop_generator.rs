// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CabinetWithdrawDataVirtualTable {
  #[doc = "source-name: ReceiveEvent"]
  pub receive_event: u64,
  #[doc = "source-name: ReceiveEventWithResult"]
  pub receive_event_with_result: u64,
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: Show"]
  pub show: u64,
  #[doc = "source-name: ShowFromLua"]
  pub show_from_lua: u64,
  #[doc = "source-name: Hide"]
  pub hide: u64,
  #[doc = "source-name: IsAgentActive"]
  pub is_agent_active: u64,
  #[doc = "source-name: Update"]
  pub update: u64,
  #[doc = "source-name: IsActivatable"]
  pub is_activatable: u64,
  #[doc = "source-name: GetAddonId"]
  pub get_addon_id: u64,
  #[doc = "source-name: OnGameEvent"]
  pub on_game_event: u64,
  #[doc = "source-name: OnLevelChange"]
  pub on_level_change: u64,
  #[doc = "source-name: OnClassJobChange"]
  pub on_class_job_change: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CabinetWithdrawDataVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentCabinetWithdraw.CabinetWithdrawData),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_ADDON_ID_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentCabinetWithdraw.CabinetWithdrawData))->uint";
  pub const GET_ADDON_ID_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const HIDE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentCabinetWithdraw.CabinetWithdrawData))->void";
  pub const HIDE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_ACTIVATABLE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentCabinetWithdraw.CabinetWithdrawData))->bool";
  pub const IS_ACTIVATABLE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_AGENT_ACTIVE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentCabinetWithdraw.CabinetWithdrawData))->bool";
  pub const IS_AGENT_ACTIVE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ON_CLASS_JOB_CHANGE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentCabinetWithdraw.CabinetWithdrawData),None:byte)->void";
  pub const ON_CLASS_JOB_CHANGE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ON_GAME_EVENT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentCabinetWithdraw.CabinetWithdrawData),None:global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentGameEvent)->void";
  pub const ON_GAME_EVENT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ON_LEVEL_CHANGE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentCabinetWithdraw.CabinetWithdrawData),None:byte,None:ushort)->void";
  pub const ON_LEVEL_CHANGE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RECEIVE_EVENT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentCabinetWithdraw.CabinetWithdrawData),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkValue),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkValue),None:uint,None:ulong)->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkValue)";
  pub const RECEIVE_EVENT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const RECEIVE_EVENT_WITH_RESULT_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentCabinetWithdraw.CabinetWithdrawData),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkValue),None:pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkValue),None:uint,None:ulong)->pointer(global::FFXIVClientStructs.FFXIV.Component.GUI.AtkValue)";
  pub const RECEIVE_EVENT_WITH_RESULT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SHOW_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentCabinetWithdraw.CabinetWithdrawData))->void";
  pub const SHOW_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SHOW_FROM_LUA_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentCabinetWithdraw.CabinetWithdrawData),None:int,None:pointer(int),None:long)->void";
  pub const SHOW_FROM_LUA_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentCabinetWithdraw.CabinetWithdrawData),None:uint)->void";
  pub const UPDATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
