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

pub(super) struct UpstreamMappedState {
  pub(super) snapshot: PresenceSnapshot,
  pub(super) territory_available: bool
}

/// CollectContext.GetPlayerStatus: loading is not an admission predicate. The
/// raw host territory may be unavailable before Dalamud's client-state territory
/// would change; distinguish that fallback from a publishable destination.
pub(super) fn map_upstream_state<M: MetadataProvider + ?Sized>(
  raw: &AnFfxivPresenceStateV1,
  data: &mut M,
  captured_at: i64
) -> core::result::Result<UpstreamMappedState, MetadataFailure> {
  struct UpstreamMetadata<'a, M: ?Sized> {
    data: &'a mut M,
    territory_available: bool
  }
  impl<M: MetadataProvider + ?Sized> MetadataProvider for UpstreamMetadata<'_, M> {
    fn world(&mut self, id: u32) -> core::result::Result<WorldInfo, DataClientError> {
      self.data.world(id)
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
      match self.data.territory(id) {
        Ok(info) => {
          self.territory_available = true;
          Ok(info)
        }
        Err(DataClientError::MissingRow) => Ok(fallback(format!("Unknown Territory {id}"))),
        result => result
      }
    }
    fn class_job(&mut self, id: u32) -> core::result::Result<ClassJobInfo, DataClientError> {
      let mut job = self.data.class_job(id)?;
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
      self.data.online_status(id)
    }
  }
  let mut data = UpstreamMetadata {
    data,
    territory_available: false
  };
  let mut snapshot = map_state(raw, Some(&mut data), captured_at)?.snapshot;
  snapshot.mode = Field::known(SessionMode::InGame);
  Ok(UpstreamMappedState {
    snapshot,
    territory_available: data.territory_available
  })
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
  let duty_known = known(raw.known, KNOWN_CONDITIONS) || known(raw.known, KNOWN_DUTY_CONDITION);
  let cutscene_known = known(raw.known, KNOWN_CONDITIONS) || known(raw.known, KNOWN_CUTSCENE_CONDITIONS);
  let in_duty = duty_known && raw.condition_flags[Conditions::BOUND_BY_DUTY_OFFSET] != 0;
  let cutscene = cutscene_known &&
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
    Field::unknown(unknown)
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
    status.map_or_else(|| Field::unknown(unknown), |status| Field::known(status.name))
  } else {
    Field::unknown(unknown)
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
        watching_cutscene: if cutscene_known {
          Field::known(cutscene)
        } else {
          Field::unknown(unknown)
        },
        status_name
      },
      party: andromeda_richpresence_core::PartySnapshot {
        in_party: Field::unknown(unknown),
        in_duty: if duty_known {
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

#[cfg(test)]
mod knownness_tests {
  use super::*;

  struct EmptyStatus;

  impl MetadataProvider for EmptyStatus {
    fn world(&mut self, _: u32) -> core::result::Result<WorldInfo, DataClientError> {
      panic!("unknown world must not be looked up")
    }
    fn territory(&mut self, _: u32) -> core::result::Result<TerritoryInfo, DataClientError> {
      panic!("unknown territory must not be looked up")
    }
    fn class_job(&mut self, _: u32) -> core::result::Result<ClassJobInfo, DataClientError> {
      panic!("unknown job must not be looked up")
    }
    fn online_status(&mut self, id: u32) -> core::result::Result<OnlineStatusInfo, DataClientError> {
      assert_eq!(id, 0);
      Ok(OnlineStatusInfo {
        id,
        name: String::new()
      })
    }
  }

  #[test]
  fn unknown_fields_are_not_empty_or_false_observations() {
    let mut raw = AnFfxivPresenceStateV1::default();
    // Stale bytes must never override missing known bits.
    raw.free_company_tag[..3].copy_from_slice(b"OLD");
    raw.online_status_id = 17;
    raw.condition_flags[Conditions::BOUND_BY_DUTY_OFFSET] = 1;
    raw.condition_flags[Conditions::WATCHING_CUTSCENE_OFFSET] = 1;
    let snapshot = map_state::<EmptyStatus>(&raw, Some(&mut EmptyStatus), 100)
      .unwrap()
      .snapshot;
    assert_eq!(snapshot.player.fc_tag, Field::unknown(UnknownReason::Unavailable));
    assert_eq!(snapshot.status.status_name, Field::unknown(UnknownReason::Unavailable));
    assert_eq!(snapshot.status.afk, Field::unknown(UnknownReason::Unavailable));
    assert_eq!(
      snapshot.status.watching_cutscene,
      Field::unknown(UnknownReason::Unavailable)
    );
    assert_eq!(snapshot.party.in_duty, Field::unknown(UnknownReason::Unavailable));

    raw.known = KNOWN_FREE_COMPANY_TAG | KNOWN_ONLINE_STATUS_ID | KNOWN_CONDITIONS;
    raw.free_company_tag = [0; 64];
    raw.online_status_id = 0;
    raw.condition_flags = [0; 112];
    let snapshot = map_state(&raw, Some(&mut EmptyStatus), 100).unwrap().snapshot;
    assert_eq!(snapshot.player.fc_tag, Field::known(None));
    assert_eq!(snapshot.status.status_name, Field::known(String::new()));
    assert_eq!(snapshot.status.afk, Field::known(false));
    assert_eq!(snapshot.status.watching_cutscene, Field::known(false));
    assert_eq!(snapshot.party.in_duty, Field::known(false));

    raw.known &= !KNOWN_CONDITIONS;
    raw.known |= KNOWN_CUTSCENE_CONDITIONS;
    raw.condition_flags[58] = 1;
    let partial = map_state(&raw, Some(&mut EmptyStatus), 100).unwrap().snapshot;
    assert_eq!(partial.status.watching_cutscene, Field::known(true));
    assert_eq!(partial.party.in_duty, Field::unknown(UnknownReason::Unavailable));
    raw.known |= KNOWN_DUTY_CONDITION;
    raw.condition_flags[34] = 1;
    let partial = map_state(&raw, Some(&mut EmptyStatus), 100).unwrap().snapshot;
    assert_eq!(partial.party.in_duty, Field::known(true));

    let without_metadata = map_state::<EmptyStatus>(&raw, None, 100).unwrap().snapshot;
    assert_eq!(
      without_metadata.status.status_name,
      Field::unknown(UnknownReason::Unavailable)
    );
    println!("RICHPRESENCE_KNOWNNESS_BODY_DONE unknown_preserved=true known_empty_preserved=true");
  }
}
