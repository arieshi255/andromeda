use std::time::Instant;
use std::{
  collections::{BTreeMap, BTreeSet, HashMap},
  ffi::c_void,
  mem::{MaybeUninit, size_of},
  path::Path,
  ptr,
  sync::Arc,
  thread
};

use andromeda_abi::{ABI_MAJOR, AN_OK, AN_STATUS_NOT_READY, AnHeader, AnStatus, AnStr};
use andromeda_common::adapters::GameRequirement;
use andromeda_common::lifecycle::{LifecycleDispatchOutcome, LifecycleRuntime};

use crate::ui::plugin_api::with_scope;

use super::super::inventory::PluginState;
use super::{
  catalog::*, discovery::*, interfaces::*, model::*, parser::parse_plugin_descriptor, render_lane::try_enter,
  session::*
};

thread_local! {
  static DISPATCHING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
  static LIFECYCLE_EVENT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

static HOST_INIT_COMPLETE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

struct DispatchGuard;

impl DispatchGuard {
  fn enter() -> Option<Self> {
    DISPATCHING.with(|dispatching| if dispatching.replace(true) { None } else { Some(Self) })
  }
}

impl Drop for DispatchGuard {
  fn drop(&mut self) {
    DISPATCHING.with(|dispatching| dispatching.set(false));
  }
}

pub(super) fn owns_render_thread() -> bool {
  let current = thread::current().id();
  let (accepted, owner, fenced) = {
    let mut manager = lock_manager();
    if manager.handoff_fence.is_some() {
      (false, manager.render_owner, true)
    } else {
      let result = match manager.render_owner {
        Some(owner) => (owner == current, Some(owner)),
        None => {
          manager.render_owner = Some(current);
          (true, None)
        }
      };
      (result.0, result.1, false)
    }
  };
  if !accepted {
    log_message(format!(
      "render dispatch rejected on non-owner thread {current:?}; owner={owner:?} fenced={fenced}"
    ));
  }
  accepted
}

fn can_process_render_handoff(current: thread::ThreadId) -> bool {
  let owner = lock_manager().render_owner;
  super::render_lane::has_pending_for(current, owner)
}

pub(super) fn take_restart_notice() -> bool {
  let mut manager = lock_manager();
  let pending = manager.restart_notice_pending;
  manager.restart_notice_pending = false;
  pending
}

pub(crate) fn lifecycle_event_active() -> bool {
  LIFECYCLE_EVENT.with(std::cell::Cell::get)
}

fn with_lifecycle_event<T>(operation: impl FnOnce() -> T) -> T {
  LIFECYCLE_EVENT.with(|active| {
    let previous = active.replace(true);
    let result = operation();
    active.set(previous);
    result
  })
}

fn with_event_scope<T>(adapter: bool, operation: impl FnOnce() -> T) -> T {
  // Typed callbacks may discover other interfaces. Drawing still requires an
  // active frame; common.lifecycle keeps its established callback policy.
  if adapter { operation() } else { with_lifecycle_event(operation) }
}

pub(crate) fn publish_host_init_complete() {
  if HOST_INIT_COMPLETE.load(std::sync::atomic::Ordering::Acquire) {
    return;
  }
  if crate::host_publication::production().publish_milestone(andromeda_abi::lifecycle::AN_LIFECYCLE_HOST_INIT_COMPLETE) ==
    AN_OK
  {
    HOST_INIT_COMPLETE.store(true, std::sync::atomic::Ordering::Release);
  } else {
    log_message("HOST_INIT_COMPLETE publication failed; host remains gated");
  }
}

pub(crate) fn publish_render_available() {
  let status =
    crate::host_publication::production().publish_milestone(andromeda_abi::lifecycle::AN_LIFECYCLE_RENDER_AVAILABLE);
  if status != AN_OK {
    log_message(format!("RENDER_AVAILABLE publication failed: status {status}"));
  }
}

#[cfg(test)]
pub(crate) fn initialize_test_host() {
  publish_host_init_complete();
}

pub fn draw_plugins(ctx: &egui::Context) {
  install_callback_scope_hooks();
  let current = thread::current().id();
  if !owns_render_thread() && !can_process_render_handoff(current) {
    return;
  }
  let Some(_render_lane) = try_enter() else {
    log_message("render lane busy; forwarding plugin dispatch");
    return;
  };
  if !super::catalog::apply_pending_render_owner_changes() {
    return;
  }
  // Owner selection can race between the optimistic admission above and lane
  // acquisition.  Recheck under the lane before touching plugin state.
  if !owns_render_thread() {
    return;
  }
  super::session::sweep_retained_message_closes();
  let Some(_dispatch_guard) = DispatchGuard::enter() else {
    log_message("reentrant plugin dispatch rejected");
    return;
  };
  if take_restart_notice() {
    log_message("render owner changed; resident plugin sessions rebound");
  }
  let pending = if HOST_INIT_COMPLETE.load(std::sync::atomic::Ordering::Acquire) {
    take_pending_dependency_order()
  } else {
    // Readiness is a gate, not a startup failure.  Keep the complete worker
    // batch intact until the host milestone is available.
    Vec::new()
  };
  for candidate in pending {
    match candidate_dependency_status(&candidate) {
      DependencyStatus::Pending => {
        lock_manager().pending.push_back(candidate);
        continue;
      }
      DependencyStatus::Blocked(reason) => {
        reject_pending_candidate(candidate, reason);
        continue;
      }
      DependencyStatus::Ready => {}
    }
    if candidate_requires_lifecycle(&candidate.manifest) && LifecycleRuntime::new().bind_selected_thread() != AN_OK {
      reject_pending_candidate(
        candidate,
        "lifecycle render owner is incompatible; restart required".to_string()
      );
    } else {
      activate_candidate(candidate);
    }
  }

  process_adapter_failures();
  finish_draining_plugins();
  stop_requested_plugins();
  reconcile_dependency_health();
  let revoked_sessions = lock_sessions()
    .values()
    .filter(|session| session.is_revoked())
    .map(|session| session.id)
    .collect::<Vec<_>>();
  crate::ui::plugin_api::prune_legacy_window_states(ctx, &revoked_sessions);
  if !dispatch_lifecycle_events() {
    return;
  }
  dispatch_requested_ui_actions(ctx);
  for id in active_plugin_order() {
    let Some(mut record) = take_plugin(&id) else { continue };
    // An earlier callback can stop a later ID from this frame's order. Keep
    // that terminal/draining state instead of stopping or quarantining it twice.
    if record.lifecycle != Lifecycle::Active {
      insert_record(record);
      continue;
    }
    if let Err(reason) = callback_dependency_status(&record) {
      stop_for_dependency(record, reason);
      reconcile_dependency_health();
      continue;
    }
    if record.session.is_revoked() {
      record.session.revoke();
      record.lifecycle = Lifecycle::Quarantined;
      record.restart_required = true;
      record.detail = Some("session revoked; restart required".to_string());
      insert_record(record);
      reconcile_dependency_health();
      continue;
    }
    if consume_disable_request(&record.id) {
      normal_stop(record);
      reconcile_dependency_health();
      continue;
    }
    let status = with_scope(ctx, record.session.id, |frame_token, scope_token| unsafe {
      call_frame(&record, frame_token, scope_token)
    });
    record.frame_calls = record.frame_calls.saturating_add(1);
    if record.session.is_revoked() {
      record.session.revoke();
      record.lifecycle = Lifecycle::Quarantined;
      record.restart_required = true;
      record.detail = Some("session revoked during frame; restart required".to_string());
      insert_record(record);
      reconcile_dependency_health();
    } else if status != AN_OK {
      quarantine(record, format!("frame returned status {status}"));
      reconcile_dependency_health();
    } else if consume_disable_request(&record.id) {
      normal_stop(record);
      reconcile_dependency_health();
    } else {
      record.lifecycle = Lifecycle::Active;
      insert_record(record);
    }
    process_all_pending_disables();
    reconcile_dependency_health();
  }
}

fn dispatch_requested_ui_actions(ctx: &egui::Context) {
  let mut requests = {
    let mut manager = lock_manager();
    let mut requests = manager.ui_requests.drain(..).collect::<Vec<_>>();
    requests.sort_by(|left, right| left.0.cmp(&right.0).then_with(|| (left.1 as u8).cmp(&(right.1 as u8))));
    requests
  };
  requests.dedup();
  let order = active_plugin_order();
  let ranks = order
    .iter()
    .enumerate()
    .map(|(rank, id)| (id.clone(), rank))
    .collect::<HashMap<_, _>>();
  requests.sort_by(|left, right| {
    ranks
      .get(&left.0)
      .unwrap_or(&usize::MAX)
      .cmp(ranks.get(&right.0).unwrap_or(&usize::MAX))
      .then_with(|| left.0.cmp(&right.0))
      .then_with(|| (left.1 as u8).cmp(&(right.1 as u8)))
  });
  for (id, action) in requests {
    let Some(record) = take_plugin(&id) else { continue };
    if record.lifecycle != Lifecycle::Active || record.session.is_revoked() {
      insert_record(record);
      reconcile_dependency_health();
      continue;
    }
    if let Err(reason) = callback_dependency_status(&record) {
      stop_for_dependency(record, reason);
      reconcile_dependency_health();
      continue;
    }
    if consume_disable_request(&id) {
      normal_stop(record);
      reconcile_dependency_health();
      continue;
    }
    let status = with_callback_scope(record.session.id, CallbackKind::UiAction, || {
      with_scope(ctx, record.session.id, |frame_token, scope_token| {
        let service = super::ui_actions::service(super::session::session_access());
        service.dispatch(
          record.session.id,
          matches!(action, UiAction::Main),
          frame_token,
          scope_token
        )
      })
    });
    if record.session.is_revoked() {
      let mut record = record;
      record.restart_required = true;
      record.lifecycle = Lifecycle::Quarantined;
      record.detail = Some("session revoked during UI action; restart required".to_string());
      insert_record(record);
      reconcile_dependency_health();
    } else if status != AN_OK {
      quarantine(record, format!("UI action returned status {status}"));
      reconcile_dependency_health();
    } else if consume_disable_request(&id) {
      normal_stop(record);
      reconcile_dependency_health();
    } else {
      insert_record(record);
    }
    process_all_pending_disables();
    reconcile_dependency_health();
  }
}

fn lifecycle_interest_present() -> bool {
  lock_manager()
    .plugins
    .values()
    .any(|record| record.lifecycle == Lifecycle::Active && record.session.lifecycle_interest())
}

fn candidate_requires_lifecycle(manifest: &PluginManifest) -> bool {
  manifest
    .required_interfaces
    .iter()
    .any(|interface| interface.name == "common.lifecycle")
}

fn reject_pending_candidate(candidate: LoadedCandidate, reason: String) {
  let id = candidate.manifest.id.clone();
  let inventory_key = candidate.inventory_key.clone();
  let rejection_state = if reason.starts_with("dependency ") {
    PluginState::Failed
  } else {
    PluginState::RestartRequired
  };
  if !lock_manager().inventory.contains_key(&inventory_key) {
    let name = candidate
      .manifest
      .name
      .clone()
      .filter(|name| !name.is_empty())
      .unwrap_or_else(|| id.clone());
    add_inventory(
      inventory_key.clone(),
      discovery_view(
        Path::new("mock.dll"),
        id.clone(),
        name,
        rejection_state.clone(),
        Some(reason.clone())
      )
    );
  }
  candidate.session.revoke();
  insert_record(PluginRecord {
    id,
    version: candidate.manifest.version.clone(),
    dependencies: candidate.manifest.dependencies.clone(),
    inventory_key,
    module: candidate.module,
    session: candidate.session,
    descriptor: None,
    lifecycle: Lifecycle::Quarantined,
    frame_calls: 0,
    stop_calls: 0,
    restart_required: rejection_state == PluginState::RestartRequired,
    detail: Some(reason),
    inventory_state: Some(rejection_state),
    has_main_ui: false,
    has_config_ui: false
  });
}

fn dispatch_lifecycle_events() -> bool {
  if !HOST_INIT_COMPLETE.load(std::sync::atomic::Ordering::Acquire) {
    return true;
  }
  let common_interest = lifecycle_interest_present();
  let drains = {
    let manager = lock_manager();
    let mut drains: Vec<andromeda_common::adapters::SharedEventDrain> = Vec::new();
    for record in manager.plugins.values().filter(|r| r.lifecycle == Lifecycle::Active) {
      if let Some(drain) = &record.session.event_drain {
        if !drains.iter().any(|old| Arc::ptr_eq(old, drain)) {
          drains.push(drain.clone());
        }
      }
    }
    drains
  };
  if !common_interest && drains.is_empty() {
    return true;
  }
  let runtime = LifecycleRuntime::new();
  let mut common = match common_interest.then(|| runtime.begin_pass()).transpose() {
    Ok(pass) => pass,
    Err(error) => {
      if error.0 != andromeda_abi::AN_STATUS_NOT_READY {
        log_message(format!("lifecycle pass could not begin: status {}", error.0));
      } else {
        log_message("lifecycle dispatch rejected on an incompatible render owner thread");
      }
      return false;
    }
  };
  let mut adapters = Vec::new();
  for drain in &drains {
    match drain.begin_pass() {
      Ok(pass) => adapters.push((pass, false)),
      Err(status) => {
        log_message(format!("adapter event pass failed: status {status}"));
        return false;
      }
    }
  }
  static ADAPTER_FIRST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
  let first = ADAPTER_FIRST.fetch_xor(true, std::sync::atomic::Ordering::Relaxed);
  let mut cursor = 0;
  let result = super::event_budget::dispatch(
    first,
    |adapter| {
      let started = Instant::now();
      // The common lifecycle pass owns callback iteration, so admission is
      // enforced here immediately before each pass step.  A prior callback
      // may have failed, disabled, or revoked a dependency; reconciliation
      // closes dependent admissions before the pass can invoke them.
      reconcile_dependency_health();
      let outcome = with_event_scope(adapter, || {
        if !adapter {
          return common.as_mut().map_or(Ok(None), |pass| {
            pass
              .step()
              .map(|outcome| {
                outcome.map(|outcome| andromeda_common::adapters::AdapterEventOutcome {
                  session_generation: outcome.session_generation,
                  slot: outcome.subscription.slot,
                  generation: outcome.subscription.generation,
                  sequence: outcome.sequence,
                  status: outcome.status
                })
              })
              .map_err(|error| error.0)
          });
        }
        for _ in 0..adapters.len() {
          let index = cursor % adapters.len();
          cursor = (index + 1) % adapters.len();
          let (pass, done) = &mut adapters[index];
          if *done {
            continue;
          }
          match pass.step()? {
            Some(outcome) => return Ok(Some(outcome)),
            None => *done = true
          }
        }
        Ok(None)
      });
      if let Ok(Some(outcome)) = &outcome {
        log_message(format!(
          "event step adapter={adapter} session={} slot={} sequence={} status={} elapsed_us={}",
          outcome.session_generation,
          outcome.slot,
          outcome.sequence,
          outcome.status,
          started.elapsed().as_micros()
        ));
      }
      outcome
    },
    |outcome| {
      process_lifecycle_outcome(LifecycleDispatchOutcome {
        session_generation: outcome.session_generation,
        subscription: andromeda_abi::lifecycle::AnSubscription {
          session_generation: outcome.session_generation,
          slot: outcome.slot,
          generation: outcome.generation
        },
        sequence: outcome.sequence,
        status: outcome.status
      });
      process_all_pending_disables();
      process_adapter_failures();
    }
  );
  if let Err(status) = result {
    log_message(format!("event dispatch failed: status {status}"));
    return false;
  }
  true
}

fn process_lifecycle_outcome(outcome: LifecycleDispatchOutcome) {
  let record_id = {
    let manager = lock_manager();
    manager
      .plugins
      .values()
      .find(|record| record.session.id == outcome.session_generation)
      .map(|record| record.id.clone())
  };
  let Some(record_id) = record_id else {
    return;
  };
  if outcome.status != AN_OK {
    if let Some(record) = take_plugin(&record_id) {
      quarantine(record, format!("lifecycle callback returned status {}", outcome.status));
    }
    return;
  }
}

fn process_all_pending_disables() {
  loop {
    let requests = {
      let mut manager = lock_manager();
      let mut ready = Vec::new();
      // A startup batch (and the current callback) owns checked-out records.
      // Keep their requests queued until their own admission boundary instead
      // of losing them while processing an unrelated resident record.
      for _ in 0..manager.disable_requests.len() {
        let id = manager.disable_requests.pop_front().expect("bounded queue iteration");
        if manager.plugins.contains_key(&id) {
          ready.push(id);
        } else {
          manager.disable_requests.push_back(id);
        }
      }
      ready
    };
    if requests.is_empty() {
      reconcile_dependency_health();
      break;
    }
    for id in requests {
      if let Some(record) = take_plugin(&id) {
        if record.lifecycle == Lifecycle::Active ||
          record.lifecycle == Lifecycle::Negotiated ||
          record.lifecycle == Lifecycle::Draining
        {
          normal_stop(record);
        } else {
          record.session.revoke();
          insert_record(PluginRecord {
            version: record.version.clone(),
            dependencies: record.dependencies.clone(),
            lifecycle: Lifecycle::Disabled,
            ..record
          });
        }
      }
    }
  }
}

#[derive(Debug)]
enum DependencyStatus {
  Ready,
  Pending,
  Blocked(String)
}

fn dependency_satisfied(
  dependencies: &std::collections::BTreeMap<String, semver::VersionReq>,
  plugins: &std::collections::HashMap<String, PluginRecord>
) -> Result<(), String> {
  for (dependency, requirement) in dependencies {
    let Some(record) = plugins.get(dependency) else {
      return Err(format!("dependency {dependency} is not Active"));
    };
    if record.lifecycle != Lifecycle::Active || record.session.is_revoked() {
      return Err(format!("dependency {dependency} is not Active"));
    }
    if record
      .version
      .as_ref()
      .is_none_or(|version| !requirement.matches(version))
    {
      return Err(format!("dependency {dependency} does not satisfy {requirement}"));
    }
  }
  Ok(())
}

fn callback_dependency_status(record: &PluginRecord) -> Result<(), String> {
  let manager = lock_manager();
  dependency_satisfied(&record.dependencies, &manager.plugins)
}

fn candidate_dependency_status(candidate: &LoadedCandidate) -> DependencyStatus {
  let manager = lock_manager();
  for (dependency, requirement) in &candidate.dependencies {
    if let Some(record) = manager.plugins.get(dependency) {
      if record.lifecycle == Lifecycle::Active &&
        !record.session.is_revoked() &&
        record
          .version
          .as_ref()
          .is_some_and(|version| requirement.matches(version))
      {
        continue;
      }
      return DependencyStatus::Blocked(format!(
        "dependency {dependency} is not Active or has incompatible version"
      ));
    }
    if manager.blocked_plugins.contains_key(dependency) {
      return DependencyStatus::Blocked(format!("dependency {dependency} failed or is unavailable"));
    }
    if manager.pending.iter().any(|pending| pending.manifest.id == *dependency) {
      return DependencyStatus::Pending;
    }
    return DependencyStatus::Blocked(format!("dependency {dependency} is unavailable"));
  }
  DependencyStatus::Ready
}

/// Topologically order one complete worker batch.  Ties retain the existing
/// lexical order, so unrelated plugins remain deterministic.
fn take_pending_dependency_order() -> Vec<LoadedCandidate> {
  let mut pending = lock_manager().pending.drain(..).collect::<Vec<_>>();
  pending.sort_by(|left, right| left.manifest.id.cmp(&right.manifest.id));
  let mut ordered = Vec::with_capacity(pending.len());
  while !pending.is_empty() {
    let available = pending.iter().position(|candidate| {
      !candidate
        .dependencies
        .keys()
        .any(|dependency| pending.iter().any(|other| &other.manifest.id == dependency))
    });
    let Some(index) = available else {
      // The discovery preflight rejects cycles.  Keep a deterministic escape
      // hatch for candidates inserted by tests or a future producer.
      ordered.append(&mut pending);
      break;
    };
    ordered.push(pending.remove(index));
  }
  ordered
}

/// Revoke dependent callbacks before the next frame when a dependency is
/// disabled, quarantined, or loses its session.  Native modules remain loaded.
fn reconcile_dependency_health() {
  loop {
    let candidates = {
      let manager = lock_manager();
      manager
        .plugins
        .values()
        .filter(|record| record.lifecycle == Lifecycle::Active)
        .filter_map(|record| {
          dependency_satisfied(&record.dependencies, &manager.plugins)
            .err()
            .map(|reason| (record.id.clone(), reason))
        })
        .collect::<Vec<_>>()
    };
    if candidates.is_empty() {
      break;
    }
    for (id, reason) in candidates {
      if let Some(record) = take_plugin(&id) {
        let inventory_key = record.inventory_key.clone();
        normal_stop(record);
        if let Some(record) = lock_manager().plugins.get_mut(&id) {
          record.detail = Some(reason.clone());
        }
        update_inventory(&inventory_key, PluginState::Unloaded, Some(reason), Some(true));
      }
    }
  }
}

/// Return active records in dependency-first order.  Only IDs are retained so
/// each callback can check out one record while all other health remains
/// authoritative in the manager.  This is deliberately recomputed for each
/// frame; callbacks are allowed to disable or revoke other plugins.
fn active_plugin_order() -> Vec<String> {
  let manager = lock_manager();
  let active = manager
    .plugins
    .values()
    .filter(|record| record.lifecycle == Lifecycle::Active)
    .map(|record| record.id.clone())
    .collect::<BTreeSet<_>>();
  let mut indegree = active.iter().map(|id| (id.clone(), 0usize)).collect::<BTreeMap<_, _>>();
  let mut dependents = active
    .iter()
    .map(|id| (id.clone(), Vec::<String>::new()))
    .collect::<BTreeMap<_, _>>();
  for id in &active {
    let Some(record) = manager.plugins.get(id) else {
      continue;
    };
    for dependency in record
      .dependencies
      .keys()
      .filter(|dependency| active.contains(*dependency))
    {
      *indegree.get_mut(id).expect("active ID has indegree") += 1;
      dependents
        .get_mut(dependency)
        .expect("active dependency has dependent list")
        .push(id.clone());
    }
  }
  let mut ready = indegree
    .iter()
    .filter_map(|(id, count)| (*count == 0).then_some(id.clone()))
    .collect::<BTreeSet<_>>();
  let mut ordered = Vec::with_capacity(active.len());
  while let Some(id) = ready.pop_first() {
    ordered.push(id.clone());
    if let Some(children) = dependents.get(&id) {
      for child in children {
        let count = indegree.get_mut(child).expect("dependent remains in graph");
        *count -= 1;
        if *count == 0 {
          ready.insert(child.clone());
        }
      }
    }
  }
  if ordered.len() != active.len() {
    // Discovery rejects cycles.  Keep a deterministic fallback for candidates
    // inserted directly by tests or future producers rather than dropping a
    // resident record from dispatch entirely.
    let present = ordered.iter().cloned().collect::<BTreeSet<_>>();
    ordered.extend(active.into_iter().filter(|id| !present.contains(id)));
  }
  ordered
}

fn stop_for_dependency(record: PluginRecord, reason: String) {
  let id = record.id.clone();
  let inventory_key = record.inventory_key.clone();
  normal_stop(record);
  if let Some(record) = lock_manager().plugins.get_mut(&id) {
    record.detail = Some(reason.clone());
  }
  update_inventory(&inventory_key, PluginState::Unloaded, Some(reason), Some(true));
}

fn take_plugin(id: &str) -> Option<PluginRecord> {
  lock_manager().plugins.remove(id)
}

pub(super) unsafe fn call_frame(record: &PluginRecord, frame_token: u64, scope_token: u64) -> AnStatus {
  let Some(descriptor) = record.descriptor else {
    return AN_STATUS_NOT_READY;
  };
  with_callback_scope(record.session.id, CallbackKind::Frame, || unsafe {
    (descriptor.frame)(descriptor.context as *mut c_void, frame_token, scope_token)
  })
}

pub(super) fn stop_requested_plugins() {
  process_all_pending_disables();
}

pub(super) fn consume_disable_request(id: &str) -> bool {
  let mut manager = lock_manager();
  if let Some(index) = manager.disable_requests.iter().position(|requested| requested == id) {
    manager.disable_requests.remove(index);
    true
  } else {
    false
  }
}

pub(super) fn normal_stop(mut record: PluginRecord) {
  // Close the host message route before checking adapter state or invoking
  // native stop.  Close is admission-only and never waits on the render
  // thread; quiescence is polled below with the adapter callbacks.
  match record.session.close_message_endpoint() {
    Ok(()) => {}
    Err(andromeda_abi::AN_STATUS_NOT_READY) => {
      record.lifecycle = Lifecycle::Draining;
      record.session.lifecycle.drain();
      record.session.close_adapter_events();
      record.detail = Some("disable pending; waiting for plugin message close".to_string());
      insert_record(record);
      return;
    }
    Err(status) => {
      record.inventory_state = Some(PluginState::Failed);
      quarantine(
        record,
        format!("plugin message close failed before stop: status {status}")
      );
      return;
    }
  }
  if let Some(status) = record.session.adapter_failure() {
    quarantine(record, format!("adapter callback returned status {status}"));
    return;
  }
  if record.session.is_revoked() {
    record.restart_required = true;
    quarantine(record, "session revoked before stop; restart required".to_string());
    return;
  }
  record.lifecycle = Lifecycle::Draining;
  record.session.lifecycle.drain();
  record.session.close_adapter_events();
  // A native callback may already own this plugin's userdata. Do not call stop
  // concurrently, and never wait for it on the render/game thread. Poll later.
  if !record.session.session_quiescent() {
    record.detail = Some("disable pending; waiting for admitted plugin message/adapter callbacks".to_string());
    insert_record(record);
    return;
  }
  if let Some(status) = record.session.adapter_failure() {
    quarantine(record, format!("adapter callback returned status {status}"));
    return;
  }
  if let Some(descriptor) = record.descriptor {
    record.stop_calls = record.stop_calls.saturating_add(1);
    let status = with_callback_scope(record.session.id, CallbackKind::Stop, || unsafe {
      (descriptor.stop)(descriptor.context as *mut c_void, 0)
    });
    if status != AN_OK {
      log_message(format!("plugin {} stop returned status {status}", record.id));
    }
  }
  record.session.revoke();
  record.lifecycle = Lifecycle::Disabled;
  record.detail = Some("disabled; resident module retained".to_string());
  insert_record(record);
}

fn finish_draining_plugins() {
  let ids = lock_manager()
    .plugins
    .values()
    .filter(|r| r.lifecycle == Lifecycle::Draining)
    .map(|r| r.id.clone())
    .collect::<Vec<_>>();
  for id in ids {
    if let Some(record) = take_plugin(&id) {
      normal_stop(record);
    }
  }
}

fn process_adapter_failures() {
  let ids = lock_manager()
    .plugins
    .values()
    .filter(|r| matches!(r.lifecycle, Lifecycle::Active | Lifecycle::Draining) && r.session.adapter_failure().is_some())
    .map(|r| r.id.clone())
    .collect::<Vec<_>>();
  for id in ids {
    if let Some(record) = take_plugin(&id) {
      let status = record
        .session
        .adapter_failure()
        .unwrap_or(andromeda_abi::AN_STATUS_FAULT);
      quarantine(record, format!("adapter callback returned status {status}"));
    }
  }
}

pub(super) fn quarantine(mut record: PluginRecord, reason: String) {
  log_message(format!("plugin {} quarantined: {reason}", record.id));
  record.session.revoke();
  record.lifecycle = Lifecycle::Quarantined;
  record.detail = Some(reason);
  insert_record(record);
}

pub(super) fn insert_record(record: PluginRecord) {
  let id = record.id.clone();
  let session = record.session.clone();
  update_inventory_from_record(&record);
  let duplicate = {
    let mut manager = lock_manager();
    if manager.plugins.contains_key(&id) {
      true
    } else {
      if record.lifecycle == Lifecycle::Active {
        manager.blocked_plugins.remove(&id);
      } else if let Some(detail) = &record.detail {
        manager.blocked_plugins.insert(id.clone(), detail.clone());
      }
      manager.plugins.insert(id.clone(), record);
      false
    }
  };
  if duplicate {
    session.revoke();
    log_message(format!("duplicate plugin id {id} rejected"));
  }
}

pub(super) fn activate_candidate(candidate: LoadedCandidate) {
  let id = candidate.manifest.id.clone();
  if !HOST_INIT_COMPLETE.load(std::sync::atomic::Ordering::Acquire) {
    lock_manager().pending.push_back(candidate);
    return;
  }
  match candidate_dependency_status(&candidate) {
    DependencyStatus::Ready => {}
    DependencyStatus::Pending => {
      lock_manager().pending.push_back(candidate);
      return;
    }
    DependencyStatus::Blocked(reason) => {
      reject_pending_candidate(candidate, reason);
      return;
    }
  }
  let inventory_key = candidate.inventory_key.clone();
  if !lock_manager().inventory.contains_key(&inventory_key) {
    let name = candidate
      .manifest
      .name
      .clone()
      .filter(|name| !name.is_empty())
      .unwrap_or_else(|| id.clone());
    add_inventory(
      inventory_key.clone(),
      discovery_view(Path::new("mock.dll"), id.clone(), name, PluginState::Loading, None)
    );
  }
  let mut record = PluginRecord {
    id: id.clone(),
    version: candidate.version.clone(),
    dependencies: candidate.dependencies.clone(),
    inventory_key,
    module: candidate.module,
    session: candidate.session,
    descriptor: None,
    lifecycle: Lifecycle::Loaded,
    frame_calls: 0,
    stop_calls: 0,
    restart_required: false,
    detail: None,
    inventory_state: None,
    has_main_ui: false,
    has_config_ui: false
  };
  record.session.bind_owner(thread::current().id());
  if !matches_selected_adapter(&candidate.manifest) {
    record.lifecycle = Lifecycle::Disabled;
    record.detail = Some("game requirement unavailable".to_string());
    record.inventory_state = Some(PluginState::Incompatible);
    record.session.revoke();
    log_message(format!("plugin {id} inactive: no game fingerprint is available"));
    insert_record(record);
    return;
  }
  if !required_interfaces_available(&record.session, &candidate.manifest.required_interfaces) {
    record.lifecycle = Lifecycle::Disabled;
    record.detail = Some("required interface unavailable".to_string());
    record.inventory_state = Some(PluginState::Incompatible);
    record.session.revoke();
    log_message(format!("plugin {id} inactive: required interface unavailable"));
    insert_record(record);
    return;
  }
  if consume_disable_request(&id) {
    record.lifecycle = Lifecycle::Disabled;
    record.detail = Some("disabled before activation".to_string());
    record.session.revoke();
    insert_record(record);
    return;
  }
  record.lifecycle = Lifecycle::Negotiated;
  let mut output = MaybeUninit::<andromeda_abi::AnPluginV1>::uninit();
  let status = unsafe {
    with_callback_scope(record.session.id, CallbackKind::Entry, || {
      record.module.entry.invoke(
        ABI_MAJOR,
        record.session.host() as *const AnHeader,
        output.as_mut_ptr().cast(),
        size_of::<andromeda_abi::AnPluginV1>() as u32
      )
    })
  };
  // Entry is a native callback too: it may synchronously revoke or disable a
  // dependency.  Reconcile before admitting the next callback in this same
  // startup pass.
  process_all_pending_disables();
  reconcile_dependency_health();
  let disabled_during_entry = consume_disable_request(&id);
  if status != AN_OK {
    record.inventory_state = Some(PluginState::Failed);
    quarantine(record, format!("entry returned status {status}"));
    return;
  }
  if record.session.is_revoked() {
    quarantine(record, "session revoked during entry; start blocked".to_string());
    return;
  }
  if disabled_during_entry {
    // Entry negotiated a descriptor, but start never ran: there is no started
    // plugin state for stop to tear down.
    record.lifecycle = Lifecycle::Disabled;
    record.detail = Some("disabled during entry; start blocked".to_string());
    record.session.revoke();
    insert_record(record);
    return;
  }
  let descriptor = match descriptor_from_raw(output.as_ptr().cast(), size_of::<andromeda_abi::AnPluginV1>() as u32) {
    Ok(descriptor) => descriptor,
    Err(status) => {
      record.inventory_state = Some(PluginState::Failed);
      quarantine(record, format!("invalid entry descriptor status {status}"));
      return;
    }
  };
  record.descriptor = Some(descriptor);
  if let Err(reason) = callback_dependency_status(&record) {
    record.inventory_state = Some(PluginState::Failed);
    quarantine(record, reason);
    return;
  }
  let status = with_callback_scope(record.session.id, CallbackKind::Start, || unsafe {
    (descriptor.start)(descriptor.context as *mut c_void, record.session.host())
  });
  process_all_pending_disables();
  reconcile_dependency_health();
  let disabled_during_start = consume_disable_request(&id);
  if status != AN_OK {
    record.inventory_state = Some(PluginState::Failed);
    quarantine(record, format!("start returned status {status}"));
    return;
  }
  if record.session.is_revoked() {
    quarantine(record, "session revoked during start; activation blocked".to_string());
    return;
  }
  if disabled_during_start {
    normal_stop(record);
    return;
  }
  if let Err(reason) = callback_dependency_status(&record) {
    record.inventory_state = Some(PluginState::Failed);
    quarantine(record, reason);
    return;
  }
  let capabilities = super::ui_actions::service(super::session::session_access()).capabilities(record.session.id);
  record.has_main_ui = capabilities.0;
  record.has_config_ui = capabilities.1;
  let lifecycle_status = record.session.lifecycle.activate();
  if lifecycle_status != AN_OK {
    record.inventory_state = Some(PluginState::Failed);
    quarantine(
      record,
      format!("lifecycle activation returned status {lifecycle_status}")
    );
    return;
  }
  let action_status = super::ui_actions::service(super::session::session_access()).activate_session(record.session.id);
  if action_status != AN_OK {
    record.inventory_state = Some(PluginState::Failed);
    quarantine(record, format!("UI action activation returned status {action_status}"));
    return;
  }
  if let Some(drain) = &record.session.event_drain {
    let status = drain.activate_session(record.session.id);
    if status != AN_OK {
      quarantine(record, format!("adapter event activation returned status {status}"));
      return;
    }
  }
  let message_status = record.session.activate_message_endpoint();
  if message_status != AN_OK {
    record.inventory_state = Some(PluginState::Failed);
    quarantine(
      record,
      format!("plugin message activation returned status {message_status}")
    );
    return;
  }
  record.lifecycle = Lifecycle::Active;
  log_message(format!("plugin {id} active"));
  insert_record(record);
}

pub(super) fn required_interfaces_available(session: &Arc<Session>, required: &[RequiredInterface]) -> bool {
  with_callback_scope(session.id, CallbackKind::Internal, || {
    required.iter().all(|interface| {
      let mut output = ptr::null();
      let status = unsafe {
        host_query(
          session.context(),
          an_str(&interface.name),
          interface.major,
          interface.min_minor,
          interface.min_size,
          &mut output
        )
      };
      status == AN_OK && !output.is_null()
    })
  })
}

pub(super) fn descriptor_from_raw(raw: *const u8, available: u32) -> Result<PluginDescriptor, AnStatus> {
  let parsed = unsafe { parse_plugin_descriptor(raw, available) }?;
  Ok(PluginDescriptor {
    context: parsed.context,
    start: parsed.start,
    frame: parsed.frame,
    stop: parsed.stop
  })
}

pub(super) fn matches_selected_adapter(manifest: &PluginManifest) -> bool {
  let requirements = manifest.games.as_ref().map(|games| {
    games
      .iter()
      .map(|game| {
        let game_id = match game.id.as_deref() {
          Some(id) => Some(id.parse().ok()?),
          None => None
        };
        Some(GameRequirement {
          game_id,
          version: game.version.clone(),
          fingerprint: game.fingerprint.clone()
        })
      })
      .collect::<Option<Vec<_>>>()
  });
  let Some(requirements) = requirements else {
    return crate::adapters::matches_requirements(manifest.fingerprint.as_deref(), None);
  };
  let Some(requirements) = requirements else {
    return false;
  };
  crate::adapters::matches_requirements(manifest.fingerprint.as_deref(), Some(&requirements))
}

pub(super) fn an_str(value: &str) -> AnStr {
  AnStr {
    ptr: value.as_ptr(),
    len: value.len() as u64
  }
}
