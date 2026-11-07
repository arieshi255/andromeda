use super::*;

#[derive(Clone, Copy)]
pub(super) struct PendingInput {
  pub(super) ingress: SilenceIngress,
  pub(super) ticket: Option<InputAdmissionTicket>
}

pub(super) struct PendingIngress {
  pub(super) ingress: SilenceIngress,
  pub(super) ticket: InputAdmissionTicket
}

#[derive(Default)]
pub(super) struct TimestampAnchor(Option<(SourceIdentity, u64, i64)>);

impl TimestampAnchor {
  pub(super) fn normalize(&mut self, owned: &mut OwnedState, source: &SourceIdentity) {
    if let Some((previous, sequence, captured_at)) = &self.0 {
      if previous == source && *sequence == owned.value.sample_sequence {
        // Integer-second projection must not make the same producer sample
        // look mutated to the reducer. Its receipt and actual age stay intact.
        owned.captured_at = *captured_at;
        return;
      }
    }
    self.0 = Some((source.clone(), owned.value.sample_sequence, owned.captured_at));
  }
}

impl Mailbox {
  #[cfg(test)]
  pub(super) fn try_state(&self, state: OwnedState) -> bool {
    self
      .begin_ingress(state.received_at)
      .is_some_and(|ingress| self.try_state_with_ingress(state, ingress))
  }

  #[cfg(test)]
  pub(super) fn try_absence(&self, state: OwnedState) -> bool {
    self
      .begin_ingress(state.received_at)
      .is_some_and(|ingress| self.try_absence_with_ingress(state, ingress))
  }

  pub(super) fn begin_ingress(&self, received_at: Instant) -> Option<PendingInput> {
    if self.stopped.load(Ordering::Acquire) {
      return None;
    }
    let Some(revision) = self.ingress_revision.fetch_add(1, Ordering::AcqRel).checked_add(1) else {
      self.request_clear_with(ClearCause::FrameInvalid);
      return None;
    };
    let ingress = SilenceIngress::new(
      self.clear_epoch.load(Ordering::Acquire),
      revision,
      received_at,
      false,
      false
    );
    if self.upstream_policy.load(Ordering::Acquire) {
      return Some(PendingInput { ingress, ticket: None });
    }
    // Notify the live transport immediately, even while the plugin worker is
    // blocked in metadata. The queued envelope coalesces data, not this fence.
    let admission = match self.revocation_handle.try_lock() {
      Ok(slot) => match slot.as_ref() {
        Some(handle) if handle.persistent_presence() => Ok(None),
        Some(handle) => handle.admit_input(ingress).map(Some),
        None => Ok(None)
      },
      Err(_) => Err(TransportError::Lifecycle("callback ingress handle busy"))
    };
    match admission {
      Ok(ticket) => Some(PendingInput { ingress, ticket }),
      Err(_) => {
        self.request_clear_with(ClearCause::FrameInvalid);
        None
      }
    }
  }
}

pub(super) fn candidate(
  owned: &OwnedState,
  config: &PluginConfig,
  ingress: SilenceIngress
) -> Option<SilencePermissionCandidate> {
  let raw = &owned.value;
  let age = raw
    .sample_age_millis
    .saturating_add(owned.received_at.elapsed().as_millis().min(u64::MAX as u128) as u64);
  if !hold::valid_ready_observation(raw) ||
    age >= TRANSPORT_LEASE.as_millis() as u64 ||
    !config.policy.consent_granted ||
    !config.publishing_ready() ||
    config.policy.hide_entirely_when_afk ||
    config.policy.hide_in_cutscene ||
    !known(raw.known, KNOWN_CHARACTER_NAME) ||
    copied_text(&raw.character_name).is_none() ||
    !(known(raw.known, KNOWN_CONDITIONS) || known(raw.known, KNOWN_CUTSCENE_CONDITIONS)) ||
    !known(raw.known, KNOWN_ONLINE_STATUS_ID) ||
    !known(raw.known, KNOWN_ONLINE) ||
    !known(raw.known, KNOWN_LOADING) ||
    raw.online_state != ONLINE_ONLINE ||
    raw.loading_state != LOADING_LOADED
  {
    return None;
  }
  Some(SilencePermissionCandidate::new(SilenceIngress::new(
    ingress.lifecycle,
    ingress.revision,
    ingress.received_at,
    true,
    true
  )))
}

pub(super) fn prepare_admission(
  transport: &mut Option<Box<dyn PresenceSink>>,
  backend: &mut Box<dyn WorkerBackend>,
  config: &PluginConfig,
  config_usable: bool,
  input: PendingInput,
  mailbox: &Mailbox
) -> Result<Option<PendingIngress>, TransportFailure> {
  if transport.is_none() {
    if !config_usable || !config.policy.consent_granted || !config.publishing_ready() {
      return Ok(None);
    }
    let mut transport_config = TransportConfig::new(config.app_id.clone());
    transport_config.freshness_lease = TRANSPORT_LEASE;
    transport_config.max_payload_bytes = 16 * 1024;
    *transport = Some(backend.open_transport(transport_config)?);
  }
  let Some(transport) = transport.as_deref_mut() else {
    return Ok(None);
  };
  if !transport.supports_silence_admission() {
    return Ok(None);
  }
  // Publish the callback capability before mapping or metadata opening. A
  // newer callback can now invalidate this ticket without waiting for us.
  if let Some(handle) = transport.revocation_handle() {
    if !mailbox.publish_revocation_handle(handle, input.ingress.lifecycle) {
      return Err(TransportFailure::Lifecycle);
    }
  }
  let ticket = match input.ticket {
    Some(ticket) => ticket,
    None => transport.admit_input(input.ingress)?
  };
  Ok(Some(PendingIngress {
    ingress: input.ingress,
    ticket
  }))
}

pub(super) fn transport_owns_lease(publish_gate: &PublishGate, transport: Option<&dyn PresenceSink>) -> bool {
  let Some(transport) = transport else {
    return false;
  };
  transport.supports_silence_admission() &&
    publish_gate.publication_receipt.is_some() &&
    transport.current_publication_receipt() == publish_gate.publication_receipt &&
    publish_gate.published_source.is_some() &&
    publish_gate.last_activity.is_some() &&
    !publish_gate.clear_requested
}
