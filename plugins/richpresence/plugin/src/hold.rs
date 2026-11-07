use super::*;

impl Mailbox {
  pub(super) fn replace_pending_absence(&self, state: QueuedState) -> bool {
    // Coalesce a normal callback burst while retaining the bounded handoff
    // that survives contention on the ready slot. The worker cannot dequeue
    // through absence_handoff until this replacement is complete.
    let Ok(receiver) = self.absence_receiver.try_lock() else {
      return false;
    };
    let _ = receiver.try_recv();
    self.absence_sender.try_send(state).is_ok()
  }
}

#[cfg(test)]
static AFTER_TAKE: std::sync::OnceLock<Mutex<Option<(Sender<()>, Receiver<()>)>>> = std::sync::OnceLock::new();

#[cfg(test)]
pub(super) fn install_after_take_pause() -> (Receiver<()>, Sender<()>) {
  let (entered_tx, entered_rx) = mpsc::channel();
  let (resume_tx, resume_rx) = mpsc::channel();
  *AFTER_TAKE.get_or_init(|| Mutex::new(None)).lock().unwrap() = Some((entered_tx, resume_rx));
  (entered_rx, resume_tx)
}

#[cfg(test)]
pub(super) fn pause_after_take() {
  if let Some((entered, resume)) = AFTER_TAKE.get_or_init(|| Mutex::new(None)).lock().unwrap().take() {
    let _ = entered.send(());
    let _ = resume.recv_timeout(Duration::from_secs(3));
  }
}

pub(super) fn published_source_changed(publish_gate: &PublishGate, source: &SourceIdentity) -> bool {
  publish_gate
    .published_source
    .as_ref()
    .is_some_and(|previous| previous != source)
}

pub(super) fn valid_ready_observation(value: &AnFfxivPresenceStateV1) -> bool {
  valid_snapshot_header(value) &&
    value.observation_kind == OBSERVATION_KIND_READY &&
    value.observation_provenance == OBSERVATION_PROVENANCE_NATIVE_READY &&
    value.flags == (FLAG_PRODUCER_READY | FLAG_STATE_KNOWN | FLAG_CHARACTER_CONTINUITY) &&
    value.owner_generation != 0 &&
    value.continuity_epoch != 0 &&
    value.sample_sequence != 0
}

pub(super) fn valid_absence_observation(value: &AnFfxivPresenceStateV1) -> bool {
  valid_snapshot_header(value) &&
    value.observation_kind == OBSERVATION_KIND_LOCAL_CHARACTER_ABSENT &&
    value.observation_provenance == OBSERVATION_PROVENANCE_LOGGED_IN_LOCAL_CHARACTER_MISSING &&
    value.flags == (FLAG_PRODUCER_READY | FLAG_LOCAL_CHARACTER_ABSENT) &&
    value.owner_generation != 0 &&
    value.continuity_epoch != 0 &&
    value.sample_sequence != 0 &&
    value.known == 0 &&
    value.content_id == 0 &&
    value.character_name.iter().all(|byte| *byte == 0) &&
    value.free_company_tag.iter().all(|byte| *byte == 0) &&
    value.current_world_id == 0 &&
    value.home_world_id == 0 &&
    value.job_id == 0 &&
    value.level == 0 &&
    value.online_status_id == 0 &&
    value.online_state == 0 &&
    value.loading_state == 0 &&
    value.territory_id == 0 &&
    value.map_id == 0 &&
    value.party_count == 0 &&
    value.party_known == 0 &&
    value.housing_ward == 0 &&
    value.public_instance_id == 0 &&
    value.condition_flags.iter().all(|byte| *byte == 0)
}

pub(super) fn absence_age_valid(config: &PluginConfig, owned: &OwnedState) -> bool {
  let max_age_millis = config.policy.snapshot_max_age_seconds.max(0).saturating_mul(1000) as u64;
  let elapsed_millis = owned.received_at.elapsed().as_millis().min(u64::MAX as u128) as u64;
  let effective_age = owned.value.sample_age_millis.saturating_add(elapsed_millis);
  effective_age < TRANSPORT_LEASE.as_millis() as u64 &&
    effective_age <= max_age_millis &&
    owned
      .received_at
      .checked_sub(Duration::from_millis(owned.value.sample_age_millis))
      .is_some()
}

pub(super) fn can_defer_territory_missing_row(
  config: &PluginConfig,
  config_usable: bool,
  owned: &OwnedState,
  queued_hold_epoch: u64,
  mailbox: &Mailbox,
  source: &SourceIdentity,
  publish_gate: &PublishGate,
  transport: Option<&dyn PresenceSink>,
  hold_reason: Option<andromeda_richpresence_transport::HoldReason>,
  config_stamp_unchanged: bool
) -> bool {
  if !valid_ready_observation(&owned.value) ||
    !config_usable ||
    !config.policy.consent_granted ||
    !config.publishing_ready() ||
    !config_stamp_unchanged ||
    mailbox.stopped.load(Ordering::Acquire) ||
    mailbox.absence_handoff.load(Ordering::Acquire) ||
    owned.clear_epoch != mailbox.clear_epoch.load(Ordering::Acquire) ||
    queued_hold_epoch != mailbox.hold_epoch.load(Ordering::Acquire) ||
    publish_gate.clear_requested ||
    hold_reason != Some(andromeda_richpresence_transport::HoldReason::Absence) ||
    publish_gate.last_activity.is_none() ||
    publish_gate.published_config.as_ref() != Some(config) ||
    publish_gate.published_source.as_ref() != Some(source) ||
    !known(owned.value.known, KNOWN_CHARACTER_NAME) ||
    copied_text(&owned.value.character_name).is_none() ||
    !known(owned.value.known, KNOWN_ONLINE) ||
    owned.value.online_state != ONLINE_ONLINE ||
    !known(owned.value.known, KNOWN_LOADING) ||
    owned.value.loading_state != LOADING_LOADED ||
    !(known(owned.value.known, KNOWN_CONDITIONS) || known(owned.value.known, KNOWN_CUTSCENE_CONDITIONS)) ||
    !known(owned.value.known, KNOWN_ONLINE_STATUS_ID)
  {
    return false;
  }
  let effective_age = owned
    .value
    .sample_age_millis
    .saturating_add(owned.received_at.elapsed().as_millis().min(u64::MAX as u128) as u64);
  let max_age = config.policy.snapshot_max_age_seconds.max(0).saturating_mul(1000) as u64;
  if effective_age > max_age || effective_age >= TRANSPORT_LEASE.as_millis() as u64 {
    return false;
  }
  let Some(held_generation) = publish_gate.held_generation else {
    return false;
  };
  let Some(current_generation) = transport.and_then(PresenceSink::current_activity_generation) else {
    return false;
  };
  if held_generation != current_generation {
    return false;
  }
  let cutscene = owned.value.condition_flags[Conditions::WATCHING_CUTSCENE_OFFSET] != 0 ||
    owned.value.condition_flags[Conditions::OCCUPIED_IN_CUT_SCENE_EVENT_OFFSET] != 0 ||
    owned.value.condition_flags[Conditions::WATCHING_CUTSCENE78_OFFSET] != 0;
  let afk = owned.value.online_status_id == 17;
  !(config.policy.hide_entirely_when_afk && afk) && !(config.policy.hide_in_cutscene && cutscene)
}

pub(super) fn retain_existing_observation(
  config: &PluginConfig,
  owned: &OwnedState,
  transport: &mut Option<Box<dyn PresenceSink>>,
  publish_gate: &mut PublishGate,
  clear_diagnostics: &mut ClearDiagnostics
) -> String {
  if !absence_age_valid(config, owned) {
    clear_transport(transport, publish_gate, ClearCause::PolicyClear, clear_diagnostics);
    return "policy clear: absence observation too old".to_owned();
  }
  // The absence envelope contains no conditions or player fields. A policy
  // that hides AFK/cutscene state therefore cannot safely retain it.
  if config.policy.hide_entirely_when_afk || config.policy.hide_in_cutscene {
    clear_transport(transport, publish_gate, ClearCause::PolicyClear, clear_diagnostics);
    return "policy clear: absence cannot establish AFK/cutscene privacy".to_owned();
  }
  if !config.policy.consent_granted ||
    !config.publishing_ready() ||
    publish_gate.clear_requested ||
    publish_gate.published_config.as_ref() != Some(config) ||
    publish_gate.last_activity.is_none()
  {
    clear_transport(transport, publish_gate, ClearCause::PolicyClear, clear_diagnostics);
    return "policy clear: no matching authorized activity".to_owned();
  }
  let Some(generation) = transport.as_deref().and_then(PresenceSink::current_activity_generation) else {
    clear_transport(transport, publish_gate, ClearCause::PolicyClear, clear_diagnostics);
    return "policy clear: no ACKed activity generation".to_owned();
  };
  let received_at = owned
    .received_at
    .checked_sub(Duration::from_millis(owned.value.sample_age_millis))
    .expect("absence age was validated before retain");
  let result = transport.as_deref_mut().map(|transport| {
    transport.retain_existing(RetainExistingObservation::new(
      SOURCE,
      owned.value.sample_sequence,
      generation,
      received_at
    ))
  });
  let Some(result) = result else {
    clear_transport(transport, publish_gate, ClearCause::PolicyClear, clear_diagnostics);
    return "policy clear: transport unavailable".to_owned();
  };
  match result {
    Ok(status) if enqueue_accepted(status) => {
      publish_gate.authorize_hold(generation);
      format!(
        "policy hold: retained existing activity; retain: {}; sequence: {}",
        enqueue_label(status),
        owned.value.sample_sequence
      )
    }
    Ok(status) => {
      clear_transport(transport, publish_gate, ClearCause::PolicyClear, clear_diagnostics);
      format!(
        "policy clear: retain {}; sequence: {}",
        enqueue_label(status),
        owned.value.sample_sequence
      )
    }
    Err(error) => {
      clear_transport(transport, publish_gate, ClearCause::PolicyClear, clear_diagnostics);
      format!("policy clear: retain failed: {}", error.label())
    }
  }
}
