//! Direct port of Plugin.UpdatePresence / CollectContext behavior from
//! Bronya-Rand/Dalamud.RichPresence@c6b414d4d860c548a563f3eb152a04b858e1ad04.
//! AGPL-3.0-or-later; see ../NOTICE.md. This replaces, not extends, the custom
//! observation-lease/absence/silence admission policy.
use super::*;
use andromeda_richpresence_transport::Activity;

pub(super) fn is_logged_out(raw: &AnFfxivPresenceStateV1) -> bool {
  use andromeda_ffxiv_api::presence_state::{OBSERVATION_KIND_LOGGED_OUT, OBSERVATION_PROVENANCE_LOBBY_LOGGED_OUT};
  if !valid_snapshot_header(raw) ||
    raw.header.minor < 3 ||
    raw.observation_kind != OBSERVATION_KIND_LOGGED_OUT ||
    raw.observation_provenance != OBSERVATION_PROVENANCE_LOBBY_LOGGED_OUT ||
    raw.flags != 0
  {
    return false;
  }
  // Reuse the personal-field-zero contract, without requiring a prior player
  // sequence for a verified initial lobby-offline observation.
  let mut empty = *raw;
  empty.flags = FLAG_PRODUCER_READY | FLAG_LOCAL_CHARACTER_ABSENT;
  empty.observation_kind = OBSERVATION_KIND_LOCAL_CHARACTER_ABSENT;
  empty.observation_provenance = OBSERVATION_PROVENANCE_LOGGED_IN_LOCAL_CHARACTER_MISSING;
  empty.sample_sequence = empty.sample_sequence.max(1);
  hold::valid_absence_observation(&empty)
}

fn presence_equals(a: &Activity, b: &Activity) -> bool {
  a.details == b.details &&
    a.state == b.state &&
    a.assets == b.assets &&
    a.timestamps.as_ref().and_then(|t| t.start) == b.timestamps.as_ref().and_then(|t| t.start) &&
    a.party.as_ref().map(|p| (&p.id, p.size)) == b.party.as_ref().map(|p| (&p.id, p.size))
}

struct Runtime {
  transport: Option<Box<dyn PresenceSink>>,
  reducer: PolicyReducer,
  gate: PublishGate,
  diagnostics: ClearDiagnostics,
  last_game_presence: Option<Activity>,
  serial: u64
}

impl Runtime {
  fn new() -> Self {
    Self {
      transport: None,
      reducer: PolicyReducer::new(),
      gate: PublishGate::default(),
      diagnostics: ClearDiagnostics::default(),
      last_game_presence: None,
      serial: 0
    }
  }

  fn admit(
    &mut self,
    backend: &mut dyn WorkerBackend,
    config: &PluginConfig,
    mailbox: &Mailbox,
    ingress: Option<SilenceIngress>
  ) -> core::result::Result<InputAdmissionTicket, TransportFailure> {
    if self.transport.is_none() {
      let mut transport_config = TransportConfig::new(config.app_id.clone());
      transport_config.persistent_presence = true;
      self.transport = Some(backend.open_transport(transport_config)?);
    }
    let sink = self.transport.as_deref_mut().ok_or(TransportFailure::Lifecycle)?;
    if let Some(handle) = sink.revocation_handle() {
      let epoch = ingress.map_or_else(|| mailbox.clear_epoch.load(Ordering::Acquire), |input| input.lifecycle);
      if !mailbox.publish_revocation_handle(handle, epoch) {
        return Err(TransportFailure::Lifecycle);
      }
    }
    match ingress {
      Some(input) => sink.admit_input(input),
      None => sink.admit_presence_update()
    }
  }

  fn send(
    &mut self,
    activity: Activity,
    ticket: InputAdmissionTicket,
    config: &PluginConfig,
    mailbox: &Mailbox,
    epoch: u64
  ) -> String {
    if mailbox.stopped.load(Ordering::Acquire) || mailbox.clear_epoch.load(Ordering::Acquire) != epoch {
      return "upstream: superseded by explicit lifecycle control".to_owned();
    }
    let Some(sink) = self.transport.as_deref_mut() else {
      return "upstream: transport unavailable".to_owned();
    };
    self.serial = match self.serial.checked_add(1) {
      Some(serial) => serial,
      None => return "upstream: publication counter exhausted".to_owned()
    };
    // This is an outbound command counter, not a fabricated game observation.
    let result = sink.heartbeat(self.serial).and_then(|status| {
      if !enqueue_accepted(status) {
        return Ok(status);
      }
      sink.publish_with_admission_and_silence(ticket, PresenceSample::new(SOURCE, self.serial, activity.clone()), None)
    });
    match result {
      Ok(status) if enqueue_accepted(status) => {
        self.gate.record(activity, Instant::now(), config);
        self.gate.attempted(self.serial);
        self.gate.publication_receipt = sink.current_publication_receipt();
        "upstream: presence queued; persistent until replaced or explicitly cleared".to_owned()
      }
      Ok(_) => "upstream: publication superseded; last presence unchanged".to_owned(),
      Err(error) => format!("upstream: update failed ({}); last presence unchanged", error.label())
    }
  }

  fn clear(&mut self, cause: ClearCause) {
    clear_transport(&mut self.transport, &mut self.gate, cause, &mut self.diagnostics);
    self.last_game_presence = None;
  }

  fn menu(&mut self, backend: &mut dyn WorkerBackend, config: &PluginConfig, mailbox: &Mailbox) -> String {
    let epoch = mailbox.clear_epoch.load(Ordering::Acquire);
    let ticket = match self.admit(backend, config, mailbox, None) {
      Ok(ticket) => ticket,
      Err(error) => return format!("upstream: default presence pending ({})", error.label())
    };
    let menu = self.reducer.upstream_menu(unix_seconds());
    if self
      .gate
      .last_activity
      .as_ref()
      .is_some_and(|last| presence_equals(&menu, last))
    {
      return "upstream: In Menus; unchanged presence".to_owned();
    }
    self.send(menu, ticket, config, mailbox, epoch)
  }
}

pub(super) fn run(
  mailbox: Arc<Mailbox>,
  ui: Arc<UiSync>,
  mut backend: Box<dyn WorkerBackend>,
  config_override: Option<PathBuf>
) {
  mailbox.upstream_policy.store(true, Ordering::Release);
  let path = config_override.or_else(config_path);
  let read_config = |path: &std::path::Path| match load(path) {
    LoadResult::Loaded(config) => (config, true, true),
    LoadResult::Missing => {
      let config = PluginConfig::default();
      let writable = save(path, &config).is_ok();
      (config, writable, writable)
    }
    LoadResult::FutureVersion(_) => (PluginConfig::default(), false, false),
    LoadResult::Invalid(_) => (PluginConfig::default(), true, false)
  };
  let (mut config, mut writable, mut usable) = path
    .as_deref()
    .map(read_config)
    .unwrap_or_else(|| (PluginConfig::default(), false, false));
  let mut stamp = path.as_deref().and_then(file_stamp);
  let mut runtime = Runtime::new();
  let mut data: Option<Box<dyn MetadataProvider>> = None;
  let mut status = "upstream: waiting for configuration/consent".to_owned();
  let mut handled_epoch = mailbox.clear_epoch.load(Ordering::Acquire);
  let mut last_sequence = 0;
  let mut needs_default = true;
  let mut last_logout = None;
  loop {
    if mailbox.stopped.load(Ordering::Acquire) {
      clear_and_stop(&mut runtime.transport, &mut runtime.gate, &mut runtime.diagnostics);
      return;
    }
    let disk_stamp = path.as_deref().and_then(file_stamp);
    if disk_stamp != stamp {
      runtime.clear(ClearCause::ConfigReload);
      if let Some(path) = &path {
        (config, writable, usable) = read_config(path);
      }
      stamp = path.as_deref().and_then(file_stamp);
      discard_transport(
        &mut runtime.transport,
        &mut runtime.gate,
        ClearCause::ConfigReload,
        &mut runtime.diagnostics
      );
      data = None;
      needs_default = true;
    }
    let epoch = mailbox.clear_epoch.load(Ordering::Acquire);
    if epoch != handled_epoch {
      handled_epoch = epoch;
      mailbox.clear_pending.store(false, Ordering::Release);
      let cause = ClearCause::from_code(mailbox.clear_cause.load(Ordering::Acquire) as u8);
      // Revocation/configuration/stop are independent host controls, not game
      // update exceptions. A logout marker is handled below, never inferred.
      if mailbox.take_revocation_clear(epoch) {
        mark_transport_revoked(&mut runtime.gate, cause, &mut runtime.diagnostics);
      } else {
        runtime.clear(cause);
      }
      runtime.last_game_presence = None;
      status = "upstream: explicitly cleared".to_owned();
    }
    if let Some(control) = mailbox.take_control() {
      let next = match control {
        ControlRequest::Save(config) => config,
        ControlRequest::TogglePublishing => {
          let mut next = config.clone();
          next.policy.consent_granted = !next.policy.consent_granted;
          next
        }
      };
      if writable && next.validate().is_ok() {
        if let Some(path) = &path {
          if save(path, &next).is_ok() {
            runtime.clear(ClearCause::ConfigReload);
            discard_transport(
              &mut runtime.transport,
              &mut runtime.gate,
              ClearCause::ConfigReload,
              &mut runtime.diagnostics
            );
            config = next;
            usable = true;
            stamp = file_stamp(path);
            data = None;
            needs_default = true;
          } else {
            status = "Configuration save failed".to_owned();
          }
        }
      } else {
        status = "Configuration invalid or read-only".to_owned();
      }
    }
    if !usable || !config.policy.consent_granted || !config.publishing_ready() {
      runtime.clear(ClearCause::Consent);
      status = "upstream: configuration/consent required".to_owned();
    } else {
      if needs_default {
        status = runtime.menu(backend.as_mut(), &config, &mailbox);
        needs_default = runtime.gate.last_activity.is_none();
      }
      if let Some(queued) = mailbox.take_state() {
        let owned = queued.state;
        last_sequence = owned.value.sample_sequence;
        if owned.clear_epoch != mailbox.clear_epoch.load(Ordering::Acquire) {
          continue;
        }
        if is_logged_out(&owned.value) {
          let marker = (owned.value.owner_generation, owned.value.continuity_epoch);
          if last_logout != Some(marker) {
            status = runtime.menu(backend.as_mut(), &config, &mailbox);
            last_logout = Some(marker);
          }
        } else if owned.value.observation_kind == OBSERVATION_KIND_LOCAL_CHARACTER_ABSENT {
          // Plugin.cs:180-206: no local player => return, not ClearPresence.
          status = "upstream: no local player; last presence unchanged".to_owned();
        } else if hold::valid_ready_observation(&owned.value) {
          last_logout = None;
          if known(owned.value.known, KNOWN_FREE_COMPANY_TAG) {
            // CollectContext caches a nonempty tag before metadata lookups,
            // including an update which later throws and leaves RPC unchanged.
            let tag = copied_text(&owned.value.free_company_tag);
            runtime.reducer.collect_upstream_fc_tag(tag.as_deref());
          }
          let ticket = match runtime.admit(backend.as_mut(), &config, &mailbox, Some(queued.ingress.ingress)) {
            Ok(ticket) => ticket,
            Err(error) => {
              status = format!("upstream: input pending ({}); last presence unchanged", error.label());
              ui.update(config.clone(), view_status(&config, true, last_sequence, &status));
              thread::sleep(WORKER_TICK);
              continue;
            }
          };
          if data.is_none() {
            if let Some(language) = parse_language(&config.language) {
              match backend.open_metadata(language) {
                Ok(opened) => data = Some(opened),
                Err(error) => {
                  status = format!(
                    "upstream: metadata pending ({}); last presence unchanged",
                    error.label()
                  )
                }
              }
            }
          }
          if let Some(metadata) = data.as_deref_mut() {
            match mapping::map_upstream_state(&owned.value, metadata, owned.captured_at) {
              Ok(mapped) => {
                let snapshot = mapped.snapshot;
                let disk_unchanged = path.as_deref().and_then(file_stamp) == stamp;
                if mailbox.stopped.load(Ordering::Acquire) ||
                  !disk_unchanged ||
                  owned.clear_epoch != mailbox.clear_epoch.load(Ordering::Acquire)
                {
                  continue;
                }
                // Render frames coalesce future work; they do not revoke this
                // admitted, copied update. Requiring a quiet frame interval
                // during metadata lookup can starve every character update.
                // Explicit stop/config/lifecycle checks and transport admission
                // remain authoritative publication fences.
                let policy = policy_with_optional_fields_omitted(&config, &snapshot);
                let decision = if mapped.territory_available {
                  runtime.reducer.reduce_upstream(&policy, &snapshot, unix_seconds())
                } else {
                  // Still evaluate AFK/cutscene hiding, but do not commit a
                  // transient empty destination or its zone/timestamp changes.
                  runtime
                    .reducer
                    .clone()
                    .reduce_upstream(&policy, &snapshot, unix_seconds())
                };
                match decision {
                  Policy::Activity(_) if !mapped.territory_available => {
                    status = "upstream: territory unavailable; last presence unchanged".to_owned();
                  }
                  Policy::Activity(mut activity) => {
                    if let Some(assets) = activity.assets.as_mut() {
                      if let Some(key) = &config.assets.large_image {
                        assets.large_image = Some(key.clone());
                      }
                      if let Some(key) = &config.assets.small_image {
                        assets.small_image = Some(key.clone());
                      }
                    }
                    if runtime
                      .last_game_presence
                      .as_ref()
                      .is_none_or(|last| !presence_equals(&activity, last))
                    {
                      let count = runtime.gate.publication_count;
                      status = runtime.send(activity.clone(), ticket, &config, &mailbox, owned.clear_epoch);
                      if runtime.gate.publication_count != count {
                        runtime.last_game_presence = Some(activity);
                      }
                    } else {
                      status = "upstream: unchanged presence; no SET".to_owned();
                    }
                  }
                  Policy::Clear(ClearReason::HiddenAfk | ClearReason::HiddenCutscene) => {
                    if runtime.last_game_presence.is_some() {
                      runtime.clear(ClearCause::PolicyClear);
                    }
                    status = "upstream: hidden by AFK/cutscene rule".to_owned();
                  }
                  // The original update catch logs failures without clearing.
                  Policy::Clear(_) | Policy::Error(_) => {
                    status = "upstream: update incomplete; last presence unchanged".to_owned()
                  }
                }
              }
              Err(error) => {
                status = format!(
                  "upstream: metadata {} ({}); last presence unchanged",
                  error.stage.label(),
                  error.class.label()
                );
                if matches!(
                  error.class,
                  MetadataErrorClass::NotReady | MetadataErrorClass::Stale | MetadataErrorClass::Revoked
                ) {
                  data = None;
                }
              }
            }
          }
        }
      }
    }
    let display = worker_display_status(
      &status,
      runtime.transport.as_deref(),
      &runtime.gate,
      &runtime.diagnostics
    );
    ui.update(config.clone(), view_status(&config, true, last_sequence, &display));
    thread::sleep(WORKER_TICK);
  }
}
