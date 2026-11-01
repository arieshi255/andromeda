//! Original-address acquisition on the framework callback, not on Present.
use andromeda_ffxiv_api::native::{
  application::network::LogoutCallbackInterface,
  client::{
    game::{Conditions, object::GameObjectManager},
    system::framework::Framework,
    ui::{
      UIModuleInterface,
      agent::{AgentId, AgentLobby, AgentModule}
    }
  },
  event_bindings::projections::*,
  support::{CallError, ContextError, NativeExecutionContext, NativeProvider}
};

pub(super) struct Lobby {
  pub ui: *mut UIModuleInterface,
  pub agents: *mut AgentModule,
  pub logout: *mut LogoutCallbackInterface,
  pub logged_in: bool
}

fn read_pointer<P: NativeProvider>(context: &NativeExecutionContext<'_, P>, address: u64) -> Result<u64, ContextError> {
  let mut bytes = [0; 8];
  context.provider().read_exact(address, &mut bytes)?;
  Ok(u64::from_le_bytes(bytes))
}

pub(super) unsafe fn lobby<P: NativeProvider>(
  framework: *mut Framework,
  context: &NativeExecutionContext<'_, P>
) -> Result<Option<Lobby>, CallError> {
  let _admission = context.provider().acquire_admission().map_err(ContextError::from)?;
  context.ensure_live()?;
  if framework.is_null() {
    return Ok(None);
  }
  let ui = read_pointer(context, framework as u64 + FRAMEWORK_UI_MODULE_OFFSET as u64)?;
  if ui == 0 {
    return Ok(None);
  }
  let interface = (ui + UI_MODULE_INTERFACE_OFFSET as u64) as *mut UIModuleInterface;
  let agents = unsafe { UIModuleInterface::get_agent_module_84451f1ff7(interface, context) }?;
  if agents.is_null() {
    return Ok(None);
  }
  let agent = unsafe { AgentModule::get_agent_by_internal_id_21b1ff199e(agents, context, AgentId::LOBBY) }?;
  if agent.is_null() {
    return Ok(None);
  }
  let base = (agent as u64)
    .checked_sub(LOBBY_AGENT_INTERFACE_OFFSET as u64)
    .ok_or(ContextError::InvalidVirtualObject)?;
  let mut flag = [0];
  context
    .provider()
    .read_exact(base + AgentLobby::IS_LOGGED_IN_OFFSET as u64, &mut flag)
    .map_err(ContextError::from)?;
  context.ensure_live()?;
  Ok(Some(Lobby {
    ui: interface,
    agents,
    logout: (base + LOBBY_LOGOUT_INTERFACE_OFFSET as u64) as *mut LogoutCallbackInterface,
    logged_in: flag[0] != 0
  }))
}

pub(super) unsafe fn condition_sample<P: NativeProvider>(
  context: &NativeExecutionContext<'_, P>
) -> Result<Option<[u8; CONDITION_FLAG_COUNT]>, ContextError> {
  let _admission = context.provider().acquire_admission()?;
  let Some(conditions) = (unsafe { Conditions::instance_c55cdb79d3(context) })? else {
    return Ok(None);
  };
  let mut flags = [0; CONDITION_FLAG_COUNT];
  context
    .provider()
    .read_exact(conditions.address() + CONDITION_FLAGS_OFFSET as u64, &mut flags)?;
  context.ensure_live()?;
  Ok(Some(flags))
}

pub(super) unsafe fn local_player_sample<P: NativeProvider>(
  context: &NativeExecutionContext<'_, P>
) -> Result<Option<bool>, ContextError> {
  let _admission = context.provider().acquire_admission()?;
  let Some(objects) = (unsafe { GameObjectManager::instance_d5f3462815(context) })? else {
    return Ok(None);
  };
  let local = read_pointer(
    context,
    objects.address() + (GAME_OBJECT_ARRAYS_OFFSET + INDEX_SORTED_OFFSET) as u64
  )?;
  context.ensure_live()?;
  Ok(Some(local != 0))
}
