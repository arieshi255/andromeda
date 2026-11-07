//! Bounded copied projections for the exact 2016.07.05 client.
use crate::events::native::PresenceSample;
use andromeda_ffxiv_api::native::recovered33::client::client::{
  game::{
    GameMainPrefix, GameMainPrefixView,
    character::{BattleChara, BattleCharaView}
  },
  system::framework::Framework,
  ui::{UIModulePrefix, agent::AgentLobby}
};
use andromeda_native::support::{ContextError, NativeExecutionContext, NativeProvider};

mod config;
mod observations;

pub(crate) enum Observation {
  LobbyMissing,
  LoggedOut,
  PlayerMissing,
  Ready(PresenceSample)
}

fn field<P: NativeProvider, const N: usize>(
  context: &NativeExecutionContext<'_, P>,
  base: u64,
  extent: usize,
  offset: usize
) -> Result<[u8; N], ContextError> {
  if base == 0 || offset.checked_add(N).is_none_or(|end| end > extent) {
    return Err(ContextError::NotReadable);
  }
  let address = base.checked_add(offset as u64).ok_or(ContextError::NotReadable)?;
  if !context.provider().is_readable(address, N as u64) {
    return Err(ContextError::NotReadable);
  }
  let mut bytes = [0; N];
  context.provider().read_exact(address, &mut bytes)?;
  Ok(bytes)
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct LobbyPath {
  framework: u64,
  ui: u64,
  lobby: u64,
  logged_in: bool
}

unsafe fn lobby<P: NativeProvider>(
  context: &NativeExecutionContext<'_, P>,
  receiver: u64,
  lobby_vtable_rva: u32
) -> Result<Option<LobbyPath>, ContextError> {
  let Some(framework) = (unsafe { Framework::instance_e1ee960843(context) })? else {
    return Ok(None);
  };
  if framework.address() != receiver {
    return Err(ContextError::InvalidVirtualObject);
  }
  let ui = u64::from_le_bytes(field::<_, 8>(
    context,
    receiver,
    Framework::SOURCE_DECLARED_EXTENT,
    Framework::UI_MODULE_SOURCE_OFFSET
  )?);
  if ui == 0 {
    return Ok(None);
  }
  let lobby = u64::from_le_bytes(field::<_, 8>(
    context,
    ui,
    UIModulePrefix::SOURCE_DECLARED_EXTENT,
    UIModulePrefix::LOBBY_SOURCE_OFFSET
  )?);
  if lobby == 0 {
    return Ok(None);
  }
  let owner = u64::from_le_bytes(field::<_, 8>(
    context,
    lobby,
    AgentLobby::SOURCE_DECLARED_EXTENT,
    AgentLobby::UI_MODULE_SOURCE_OFFSET
  )?);
  let vtable = u64::from_le_bytes(field::<_, 8>(
    context,
    lobby,
    AgentLobby::SOURCE_DECLARED_EXTENT,
    AgentLobby::V_TABLE_SOURCE_OFFSET
  )?);
  // Build-specific corroboration from x64 constructors and the live observer.
  let expected = context
    .provider()
    .identity()
    .image_base
    .checked_add(u64::from(lobby_vtable_rva));
  if owner != ui || Some(vtable) != expected {
    return Err(ContextError::InvalidVirtualObject);
  }
  let flag = field::<_, 1>(
    context,
    lobby,
    AgentLobby::SOURCE_DECLARED_EXTENT,
    AgentLobby::IS_ZONE_LOGGED_IN_SOURCE_OFFSET
  )?[0];
  let logged_in = match flag {
    0 => false,
    1 => true,
    _ => return Err(ContextError::InvalidVirtualObject)
  };
  Ok(Some(LobbyPath {
    framework: receiver,
    ui,
    lobby,
    logged_in
  }))
}

/// Called on the original Framework update thread. No address becomes a Rust
/// reference, and only generated field offsets decode copied native storage.
pub(crate) unsafe fn sample<P: NativeProvider>(
  context: &NativeExecutionContext<'_, P>,
  receiver: u64,
  lobby_vtable_rva: u32
) -> Result<Observation, ContextError> {
  let _admission = context.provider().acquire_admission()?;
  context.ensure_live()?;
  let Some(before) = (unsafe { lobby(context, receiver, lobby_vtable_rva) })? else {
    context.ensure_live()?;
    return Ok(Observation::LobbyMissing);
  };
  if !before.logged_in {
    context.ensure_live()?;
    return Ok(Observation::LoggedOut);
  }
  let player = unsafe { BattleChara::get_local_player_3cab855d14(context) }?;
  let result = if let Some(player) = player {
    let character_bytes = field::<_, { BattleChara::SOURCE_DECLARED_EXTENT }>(
      context,
      player.address(),
      BattleChara::SOURCE_DECLARED_EXTENT,
      0
    )?;
    let character = BattleCharaView::new(&character_bytes).ok_or(ContextError::NotReadable)?;
    if character.object_kind() != Some(1) {
      return Err(ContextError::InvalidVirtualObject);
    }
    let game_address = unsafe { GameMainPrefix::instance_bcbe98c135(context) }?
      .ok_or(ContextError::NullAddress)?
      .address();
    let game_bytes = field::<_, { GameMainPrefix::SOURCE_DECLARED_EXTENT }>(
      context,
      game_address,
      GameMainPrefix::SOURCE_DECLARED_EXTENT,
      0
    )?;
    let game = GameMainPrefixView::new(&game_bytes).ok_or(ContextError::NotReadable)?;
    let entity = character.entity_id().ok_or(ContextError::NotReadable)?;
    let content_id = unsafe { observations::identity(context, entity) };
    let world = content_id.and_then(|id| config::world(context, receiver, id));
    let mut tag = [0; 7];
    tag[..6].copy_from_slice(&character._free_company_tag().ok_or(ContextError::NotReadable)?);
    let loading_state = game.territory_load_state().ok_or(ContextError::NotReadable)?;
    let housing = if loading_state == 2 {
      unsafe { observations::housing(context) }
    } else {
      None
    };
    let conditions = unsafe { observations::conditions(context) };
    let party_count = unsafe { observations::party(context) };
    // Readability alone is insufficient for the retained network instance.
    // The ingress freshness tracker admits this raw value only after change.
    let public_instance_id = unsafe { observations::instance(context) };
    let after_game_bytes = field::<_, { GameMainPrefix::SOURCE_DECLARED_EXTENT }>(
      context,
      game_address,
      GameMainPrefix::SOURCE_DECLARED_EXTENT,
      0
    )?;
    let after_game = GameMainPrefixView::new(&after_game_bytes).ok_or(ContextError::NotReadable)?;
    if (
      game.current_territory_type_id(),
      game.transition_territory_type_id(),
      game.map_id(),
      game.territory_load_state()
    ) != (
      after_game.current_territory_type_id(),
      after_game.transition_territory_type_id(),
      after_game.map_id(),
      after_game.territory_load_state()
    ) {
      return Err(ContextError::InvalidVirtualObject);
    }
    let after_entity = u32::from_le_bytes(field::<_, 4>(
      context,
      player.address(),
      BattleChara::SOURCE_DECLARED_EXTENT,
      BattleChara::ENTITY_ID_SOURCE_OFFSET
    )?);
    if after_entity != entity || content_id != unsafe { observations::identity(context, entity) } {
      return Err(ContextError::InvalidVirtualObject);
    }
    Observation::Ready(PresenceSample {
      character_name: character._name().ok_or(ContextError::NotReadable)?,
      current_world_id: world,
      home_world_id: world,
      content_id,
      free_company_tag: Some(tag),
      job_id: character.class_job().filter(|job| *job != 0),
      level: character.level().filter(|level| *level != 0),
      online_status_id: character.online_status(),
      online: before.logged_in,
      condition_flags: conditions,
      territory_id: game.current_territory_type_id().ok_or(ContextError::NotReadable)?,
      map_id: game.map_id().ok_or(ContextError::NotReadable)?,
      loading_state,
      party_count,
      housing_original_territory_id: housing.map(|(_, territory)| territory),
      housing_ward: housing.map(|(ward, _)| ward),
      public_instance_id
    })
  } else {
    Observation::PlayerMissing
  };
  let after_player = unsafe { BattleChara::get_local_player_3cab855d14(context) }?;
  let after = unsafe { lobby(context, receiver, lobby_vtable_rva) }?;
  context.ensure_live()?;
  if after != Some(before) || player.map(|p| p.address()) != after_player.map(|p| p.address()) {
    return Err(ContextError::InvalidVirtualObject);
  }
  Ok(result)
}

#[cfg(test)]
mod tests;
