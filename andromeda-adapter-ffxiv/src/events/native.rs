//! Original-address acquisition on the framework callback, not on Present.
use andromeda_ffxiv_api::native::{
  application::network::LogoutCallbackInterface,
  client::{
    game::{Conditions, GameMain, HousingManager, character::Character, control::Control},
    system::framework::Framework,
    ui::info::InfoProxyCrossRealm,
    ui::{
      UIModuleInterface,
      agent::{AgentId, AgentLobby, AgentModule}
    }
  },
  event_bindings::projections::*,
  support::{CallError, ContextError, NativeExecutionContext, NativeProvider}
};
use andromeda_native::support::Binding;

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

fn read_value<P: NativeProvider, T: Copy>(
  context: &NativeExecutionContext<'_, P>,
  address: u64
) -> Result<T, ContextError> {
  let mut value = core::mem::MaybeUninit::<T>::uninit();
  let bytes = unsafe { core::slice::from_raw_parts_mut(value.as_mut_ptr().cast::<u8>(), core::mem::size_of::<T>()) };
  context.provider().read_exact(address, bytes)?;
  Ok(unsafe { value.assume_init() })
}

pub(crate) enum PresenceConditions {
  Complete([u8; andromeda_ffxiv_api::condition::CONDITION_FLAG_COUNT]),
  /// Duty, occupied cutscene, watching cutscene and watching cutscene78 only.
  Presence([bool; 4])
}

impl PresenceConditions {
  pub(crate) fn copied(self) -> ([u8; 112], u64) {
    use andromeda_ffxiv_api::presence_state::*;
    match self {
      Self::Complete(flags) => (
        flags,
        KNOWN_CONDITIONS | KNOWN_DUTY_CONDITION | KNOWN_CUTSCENE_CONDITIONS
      ),
      Self::Presence(values) => {
        let mut flags = [0; 112];
        for (index, value) in [DUTY_CONDITION_INDEX, 35, 58, 78].into_iter().zip(values) {
          flags[index] = u8::from(value);
        }
        (flags, KNOWN_DUTY_CONDITION | KNOWN_CUTSCENE_CONDITIONS)
      }
    }
  }
}

pub(crate) struct PresenceSample {
  pub character_name: [u8; 64],
  pub current_world_id: Option<u16>,
  pub home_world_id: Option<u16>,
  pub content_id: Option<u64>,
  pub free_company_tag: Option<[u8; 7]>,
  pub job_id: Option<u8>,
  pub level: Option<u8>,
  pub online_status_id: Option<u8>,
  pub online: bool,
  pub condition_flags: Option<PresenceConditions>,
  pub territory_id: u32,
  pub map_id: u32,
  pub loading_state: u32,
  pub party_count: Option<u8>,
  pub housing_original_territory_id: Option<u32>,
  pub housing_ward: Option<u16>,
  pub public_instance_id: Option<u32>
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum PresenceMissingStage {
  LocalCharacter,
  GameMain
}

pub(super) enum PresenceSampleResult {
  Ready(PresenceSample),
  Missing(PresenceMissingStage)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct SampleError {
  pub stage: &'static str,
  pub error: ContextError
}

impl SampleError {
  fn at(stage: &'static str, error: impl Into<ContextError>) -> Self {
    Self {
      stage,
      error: error.into()
    }
  }
}

unsafe fn local_character<P: NativeProvider>(
  context: &NativeExecutionContext<'_, P>
) -> Result<Option<Character>, SampleError> {
  let _admission = context
    .provider()
    .acquire_admission()
    .map_err(|error| SampleError::at("character-admission", error))?;
  let Some(address) =
    (unsafe { local_player_address(context) }).map_err(|error| SampleError::at("local-player", error))?
  else {
    return Ok(None);
  };
  let mut bytes = [0u8; core::mem::size_of::<Character>()];
  context
    .provider()
    .read_exact(address, &mut bytes)
    .map_err(|error| SampleError::at("character-copy", error))?;
  context
    .ensure_live()
    .map_err(|error| SampleError::at("character-liveness", error))?;
  Ok(Some(Character { __storage: bytes }))
}

unsafe fn local_player_address<P: NativeProvider>(
  context: &NativeExecutionContext<'_, P>
) -> Result<Option<u64>, ContextError> {
  let _admission = context.provider().acquire_admission()?;
  // Use the profiled local-player slot, not an object-array ordering assumption.
  // This generated data accessor rereads the pointer; a null menu/transition
  // value must not prevent a later logged-in character from being acquired.
  let address = unsafe { Control::get_local_player_840d00bde4(context) }?;
  context.ensure_live()?;
  Ok(address.map(|address| address.address()))
}

unsafe fn character_sample(
  character: &Character,
  logged_in: bool,
  condition_flags: [u8; andromeda_ffxiv_api::condition::CONDITION_FLAG_COUNT],
  territory_id: u32,
  map_id: u32,
  loading_state: u32,
  party_count: Option<u8>,
  housing_original_territory_id: Option<u32>,
  housing_ward: Option<u16>,
  public_instance_id: Option<u32>
) -> PresenceSample {
  let character_data = unsafe { character.character_data() };
  let character_name = unsafe { core::ptr::read_unaligned(character.base_game_object__name_ptr()) };
  let raw_free_company_tag = unsafe { character._free_company_tag() };
  // The Character field is authoritative even when its seven bytes are all
  // zero: that is a known empty FC tag, not an unavailable projection.
  let free_company_tag = Some(raw_free_company_tag);
  let current_world_id = unsafe { character.current_world() };
  let home_world_id = unsafe { character.home_world() };
  let content_id = unsafe { character.content_id() };
  PresenceSample {
    character_name,
    current_world_id: (current_world_id != 0).then_some(current_world_id),
    home_world_id: (home_world_id != 0).then_some(home_world_id),
    content_id: (content_id != 0).then_some(content_id),
    free_company_tag,
    job_id: (character_data.class_job != 0).then_some(character_data.class_job),
    level: (character_data.level != 0).then_some(character_data.level),
    // OnlineStatus 0 means the Character has no status selected. Character
    // presence still makes that value known; zero is not a missing read.
    online_status_id: Some(character_data.online_status),
    online: logged_in,
    condition_flags: Some(PresenceConditions::Complete(condition_flags)),
    territory_id,
    map_id,
    loading_state,
    party_count,
    housing_original_territory_id,
    housing_ward,
    public_instance_id
  }
}

pub(super) unsafe fn presence_sample<P: NativeProvider>(
  context: &NativeExecutionContext<'_, P>,
  lobby: &Lobby,
  condition_flags: [u8; andromeda_ffxiv_api::condition::CONDITION_FLAG_COUNT]
) -> Result<PresenceSampleResult, SampleError> {
  let _admission = context
    .provider()
    .acquire_admission()
    .map_err(|error| SampleError::at("presence-admission", error))?;
  let Some(character) = (unsafe { local_character(context) })? else {
    return Ok(PresenceSampleResult::Missing(PresenceMissingStage::LocalCharacter));
  };
  let Some(game_address) =
    (unsafe { GameMain::instance_3c8ff48a9d(context) }).map_err(|error| SampleError::at("game-main", error))?
  else {
    return Ok(PresenceSampleResult::Missing(PresenceMissingStage::GameMain));
  };
  let game_base = game_address.address();
  let territory_id = read_value::<P, u32>(
    context,
    game_base + core::mem::offset_of!(GameMain, current_territory_type_id) as u64
  )
  .map_err(|error| SampleError::at("territory-read", error))?;
  let map_id = read_value::<P, u32>(
    context,
    game_base + core::mem::offset_of!(GameMain, current_map_id) as u64
  )
  .map_err(|error| SampleError::at("map-read", error))?;
  let loading_state = read_value::<P, u32>(
    context,
    game_base + core::mem::offset_of!(GameMain, territory_load_state) as u64
  )
  .map_err(|error| SampleError::at("loading-read", error))?;
  let party_count = context
    .provider()
    .binding_profile()
    .ok()
    .filter(|profile| {
      profile
        .entry(andromeda_ffxiv_api::native::binding_metadata::Binding_50f9c676df7a::SPEC.id)
        .is_ok()
    })
    .and_then(|_| unsafe { InfoProxyCrossRealm::get_party_member_count_50f9c676df(context).ok() });
  let housing_original_territory_id =
    unsafe { HousingManager::get_original_house_territory_type_id_15b1cebd3f(context).ok() }
      .filter(|territory| *territory != 0);
  let housing_manager = unsafe { HousingManager::instance_c3af06a5ea(context).ok().flatten() };
  let housing_ward = housing_manager
    .and_then(|address| unsafe {
      HousingManager::get_current_ward_779eaa2985(address.address() as *mut HousingManager, context).ok()
    })
    .and_then(map_housing_ward);
  context
    .ensure_live()
    .map_err(|error| SampleError::at("presence-liveness", error))?;
  Ok(PresenceSampleResult::Ready(unsafe {
    character_sample(
      &character,
      lobby.logged_in,
      condition_flags,
      territory_id,
      map_id,
      loading_state,
      party_count,
      housing_original_territory_id,
      housing_ward,
      None
    )
  }))
}

fn map_housing_ward(ward: i8) -> Option<u16> {
  match ward {
    -1 => None,
    0..=127 => Some(ward as u16),
    _ => None
  }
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

#[cfg(test)]
mod ward_tests {
  use super::map_housing_ward;

  #[test]
  fn housing_ward_zero_is_the_first_valid_ward() {
    assert_eq!(map_housing_ward(-1), None);
    assert_eq!(map_housing_ward(0), Some(0));
    assert_eq!(map_housing_ward(127), Some(127));
    assert_eq!(map_housing_ward(-2), None);
    assert_eq!(map_housing_ward(i8::MIN), None);
  }
}

pub(super) unsafe fn local_player_sample<P: NativeProvider>(
  context: &NativeExecutionContext<'_, P>
) -> Result<Option<bool>, ContextError> {
  Ok(unsafe { local_player_address(context) }?.map(|_| true))
}

#[cfg(test)]
mod local_player_tests;

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn generated_character_view_is_the_positive_presence_source() {
    let mut character = Character {
      __storage: [0; core::mem::size_of::<Character>()]
    };
    character.__storage[Character::BASE_GAME_OBJECT__NAME_OFFSET..Character::BASE_GAME_OBJECT__NAME_OFFSET + 6]
      .copy_from_slice(b"Mimi\0\0");
    unsafe {
      character.set_content_id(0x0102_0304_0506_0708);
      character.set_current_world(42);
      character.set_home_world(7);
      character.set__free_company_tag(*b"TAG123\0");
    }
    character.__storage[Character::BASE_CHARACTER_DATA_CLASS_JOB_OFFSET] = 19;
    character.__storage[Character::BASE_CHARACTER_DATA_LEVEL_OFFSET] = 90;
    character.__storage[Character::BASE_CHARACTER_DATA_ONLINE_STATUS_OFFSET] = 17;
    let mut conditions = [0; CONDITION_FLAG_COUNT];
    conditions[3] = 1;
    let sample = unsafe {
      character_sample(
        &character,
        true,
        conditions,
        1234,
        56,
        1,
        Some(4),
        Some(9876),
        Some(12),
        Some(3)
      )
    };
    assert_eq!(&sample.character_name[..4], b"Mimi");
    assert_eq!(sample.content_id, Some(0x0102_0304_0506_0708));
    assert_eq!(sample.current_world_id, Some(42));
    assert_eq!(sample.home_world_id, Some(7));
    assert_eq!(sample.free_company_tag, Some(*b"TAG123\0"));
    assert_eq!(sample.job_id, Some(19));
    assert_eq!(sample.level, Some(90));
    assert_eq!(sample.online_status_id, Some(17));
    assert_eq!(sample.party_count, Some(4));
    assert_eq!(sample.housing_original_territory_id, Some(9876));
    assert_eq!(sample.housing_ward, Some(12));
    assert_eq!(sample.public_instance_id, Some(3));
    assert_eq!(sample.condition_flags.unwrap().copied().0[3], 1);

    let missing = unsafe {
      character_sample(
        &Character {
          __storage: [0; core::mem::size_of::<Character>()]
        },
        false,
        [0; CONDITION_FLAG_COUNT],
        0,
        0,
        0,
        None,
        None,
        None,
        None
      )
    };
    assert_eq!(missing.current_world_id, None);
    assert_eq!(missing.home_world_id, None);
    assert_eq!(missing.content_id, None);
    assert_eq!(missing.free_company_tag, Some([0; 7]));
    assert_eq!(missing.job_id, None);
    assert_eq!(missing.level, None);
    assert_eq!(missing.online_status_id, Some(0));
  }
}
