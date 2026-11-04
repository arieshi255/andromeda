use super::*;

pub(super) fn snapshot_eligibility(raw: &AnFfxivPresenceStateV1) -> &'static str {
  if raw.flags & FLAG_STATE_KNOWN == 0 {
    return "snapshot ineligible: state-unknown";
  }
  if raw.flags & FLAG_CHARACTER_CONTINUITY == 0 {
    return "snapshot ineligible: continuity-unknown";
  }
  if !known(raw.known, KNOWN_CHARACTER_NAME) || !known(raw.known, KNOWN_TERRITORY) {
    return "snapshot ineligible: required-flags-unknown";
  }
  if !known(raw.known, KNOWN_ONLINE) || raw.online_state != ONLINE_ONLINE {
    return "snapshot ineligible: offline-or-unknown";
  }
  if !known(raw.known, KNOWN_LOADING) || raw.loading_state != LOADING_LOADED {
    return "snapshot ineligible: loading";
  }
  "snapshot eligible"
}

pub(super) fn valid_snapshot_header(value: &AnFfxivPresenceStateV1) -> bool {
  value.header.struct_size >= size_of::<AnFfxivPresenceStateV1>() as u32 &&
    value.header.major == PRESENCE_STATE_ABI_MAJOR &&
    value.header.minor >= 2
}

pub(super) fn known(known_bits: u64, bit: u64) -> bool {
  known_bits & bit != 0
}

pub(super) fn copied_text(bytes: &[u8]) -> Option<String> {
  let end = bytes.iter().position(|byte| *byte == 0).unwrap_or(bytes.len());
  std::str::from_utf8(&bytes[..end])
    .ok()
    .filter(|text| !text.is_empty())
    .map(str::to_owned)
}

/// CollectContext.GetPlayerStatus: loading is not an admission predicate.
pub(super) fn map_upstream_state<M: MetadataProvider + ?Sized>(
  raw: &AnFfxivPresenceStateV1,
  data: &mut M,
  captured_at: i64
) -> core::result::Result<PresenceSnapshot, MetadataFailure> {
  struct OriginalTerritory<'a, M: ?Sized>(&'a mut M);
  impl<M: MetadataProvider + ?Sized> MetadataProvider for OriginalTerritory<'_, M> {
    fn world(&mut self, id: u32) -> core::result::Result<WorldInfo, DataClientError> {
      self.0.world(id)
    }
    fn territory(&mut self, id: u32) -> core::result::Result<TerritoryInfo, DataClientError> {
      let fallback = |name: String| TerritoryInfo {
        id,
        name: name.clone(),
        place_name: name,
        loading_image_id: 1
      };
      if id == 0 {
        return Ok(fallback(String::new()));
      }
      match self.0.territory(id) {
        Err(DataClientError::MissingRow) => Ok(fallback(format!("Unknown Territory {id}"))),
        result => result
      }
    }
    fn class_job(&mut self, id: u32) -> core::result::Result<ClassJobInfo, DataClientError> {
      let mut job = self.0.class_job(id)?;
      job.name = job
        .name
        .split(' ')
        .map(|word| {
          let mut chars = word.chars();
          chars
            .next()
            .map_or_else(String::new, |c| c.to_uppercase().collect::<String>() + chars.as_str())
        })
        .collect::<Vec<_>>()
        .join(" ");
      Ok(job)
    }
    fn online_status(&mut self, id: u32) -> core::result::Result<OnlineStatusInfo, DataClientError> {
      self.0.online_status(id)
    }
  }
  let mut data = OriginalTerritory(data);
  let mut snapshot = map_state(raw, Some(&mut data), captured_at)?.snapshot;
  snapshot.mode = Field::known(SessionMode::InGame);
  Ok(snapshot)
}

pub(super) struct MappedState {
  pub(super) snapshot: PresenceSnapshot
}

pub(super) fn map_state<M: MetadataProvider + ?Sized>(
  raw: &AnFfxivPresenceStateV1,
  mut data: Option<&mut M>,
  captured_at: i64
) -> core::result::Result<MappedState, MetadataFailure> {
  let unknown = UnknownReason::Unavailable;
  let in_duty = known(raw.known, KNOWN_CONDITIONS) && raw.condition_flags[Conditions::BOUND_BY_DUTY_OFFSET] != 0;
  let cutscene = known(raw.known, KNOWN_CONDITIONS) &&
    (raw.condition_flags[Conditions::WATCHING_CUTSCENE_OFFSET] != 0 ||
      raw.condition_flags[Conditions::OCCUPIED_IN_CUT_SCENE_EVENT_OFFSET] != 0 ||
      raw.condition_flags[Conditions::WATCHING_CUTSCENE78_OFFSET] != 0);
  let character = if known(raw.known, KNOWN_CONTENT_ID) {
    Field::known(raw.content_id)
  } else {
    Field::unknown(unknown)
  };
  let continuity = Continuity::new(raw.owner_generation, character);
  let player_name = if known(raw.known, KNOWN_CHARACTER_NAME) {
    copied_text(&raw.character_name).map_or_else(|| Field::unknown(UnknownReason::Invalid), Field::known)
  } else {
    Field::unknown(unknown)
  };
  let fc_tag = if known(raw.known, KNOWN_FREE_COMPANY_TAG) {
    match copied_text(&raw.free_company_tag) {
      Some(tag) => Field::known(Some(tag)),
      None if in_duty => Field::unknown(UnknownReason::OmittedInDuty),
      None => Field::known(None)
    }
  } else if in_duty {
    Field::unknown(UnknownReason::OmittedInDuty)
  } else {
    Field::known(None)
  };
  let (current_world, home_world, data_center) = match data.as_deref_mut() {
    Some(data) => {
      let current = if known(raw.known, KNOWN_CURRENT_WORLD) {
        Some(
          data
            .world(u32::from(raw.current_world_id))
            .map_err(|error| classify_data_error(MetadataStage::CurrentWorld, &error))?
        )
      } else {
        None
      };
      let home = if known(raw.known, KNOWN_HOME_WORLD) {
        Some(
          data
            .world(u32::from(raw.home_world_id))
            .map_err(|error| classify_data_error(MetadataStage::HomeWorld, &error))?
        )
      } else {
        None
      };
      let dc = current.as_ref().map(|world| world.data_center_name.clone());
      (
        current.map_or_else(|| Field::unknown(unknown), |world| Field::known(world.name)),
        home.map_or_else(|| Field::unknown(unknown), |world| Field::known(world.name)),
        dc.map_or_else(|| Field::unknown(unknown), Field::known)
      )
    }
    None => (
      Field::unknown(unknown),
      Field::unknown(unknown),
      Field::unknown(unknown)
    )
  };
  let mut territory_failure = None;
  let (territory, loading_image) = match data.as_deref_mut() {
    Some(data) if known(raw.known, KNOWN_TERRITORY) => match data.territory(raw.territory_id) {
      Ok(info) => (Field::known(info.place_name), Field::known(info.loading_image_id)),
      Err(error) => {
        territory_failure = Some(classify_data_error(MetadataStage::Territory, &error));
        (Field::unknown(unknown), Field::unknown(unknown))
      }
    },
    _ => (Field::unknown(unknown), Field::unknown(unknown))
  };
  let (class_job, class_job_abbreviation) = match data.as_deref_mut() {
    Some(data) if known(raw.known, KNOWN_JOB) => {
      let info = data
        .class_job(u32::from(raw.job_id))
        .map_err(|error| classify_data_error(MetadataStage::ClassJob, &error))?;
      (Field::known(info.name), Field::known(info.abbreviation))
    }
    _ => (Field::unknown(unknown), Field::unknown(unknown))
  };
  let status_name = if known(raw.known, KNOWN_ONLINE_STATUS_ID) {
    let status = if let Some(data) = data.as_deref_mut() {
      Some(
        data
          .online_status(u32::from(raw.online_status_id))
          .map_err(|error| classify_data_error(MetadataStage::OnlineStatus, &error))?
      )
    } else {
      None
    };
    status.map_or_else(|| Field::known(String::new()), |status| Field::known(status.name))
  } else {
    Field::known(String::new())
  };
  if let Some(error) = territory_failure {
    return Err(error);
  }
  let afk = if known(raw.known, KNOWN_ONLINE_STATUS_ID) {
    Field::known(raw.online_status_id == 17)
  } else {
    Field::unknown(unknown)
  };
  let mode = if raw.flags & FLAG_STATE_KNOWN != 0 &&
    raw.flags & FLAG_CHARACTER_CONTINUITY != 0 &&
    known(raw.known, KNOWN_CHARACTER_NAME) &&
    known(raw.known, KNOWN_TERRITORY) &&
    known(raw.known, KNOWN_ONLINE) &&
    known(raw.known, KNOWN_LOADING) &&
    raw.online_state == ONLINE_ONLINE &&
    raw.loading_state == LOADING_LOADED
  {
    Field::known(SessionMode::InGame)
  } else {
    Field::unknown(UnknownReason::NotReady)
  };
  Ok(MappedState {
    snapshot: PresenceSnapshot {
      version: 1,
      sequence: raw.sample_sequence,
      captured_at: Field::known(captured_at),
      continuity,
      mode,
      player: PlayerSnapshot {
        player_name,
        fc_tag,
        current_world,
        home_world,
        data_center,
        territory,
        territory_loading_image_id: loading_image,
        ward: if known(raw.known, KNOWN_HOUSING_WARD) {
          Field::known(i32::from(raw.housing_ward))
        } else {
          Field::unknown(unknown)
        },
        instance: if known(raw.known, KNOWN_PUBLIC_INSTANCE) {
          Field::known(raw.public_instance_id)
        } else {
          Field::unknown(unknown)
        },
        class_job_id: if known(raw.known, KNOWN_JOB) {
          Field::known(u32::from(raw.job_id))
        } else {
          Field::unknown(unknown)
        },
        class_job,
        class_job_abbreviation,
        level: if known(raw.known, KNOWN_LEVEL) {
          Field::known(i32::from(raw.level))
        } else {
          Field::unknown(unknown)
        },
        zone_id: if known(raw.known, KNOWN_TERRITORY) {
          Field::known(raw.territory_id)
        } else {
          Field::unknown(unknown)
        }
      },
      status: StatusSnapshot {
        afk,
        watching_cutscene: if known(raw.known, KNOWN_CONDITIONS) {
          Field::known(cutscene)
        } else {
          Field::unknown(unknown)
        },
        status_name
      },
      party: andromeda_richpresence_core::PartySnapshot {
        in_party: Field::unknown(unknown),
        in_duty: if known(raw.known, KNOWN_CONDITIONS) {
          Field::known(in_duty)
        } else {
          Field::unknown(unknown)
        },
        cross_realm: Field::unknown(unknown),
        size: if known(raw.known, KNOWN_PARTY_COUNT) {
          Field::known(i32::from(raw.party_count))
        } else {
          Field::unknown(unknown)
        },
        max_size: Field::unknown(unknown),
        hashed_id: Field::unknown(unknown)
      }
    }
  })
}
