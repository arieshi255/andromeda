use std::time::Instant;
use std::{
  collections::{BTreeMap, BTreeSet, HashMap, HashSet},
  ffi::c_void,
  mem::{size_of, MaybeUninit},
  path::Path,
  ptr,
  sync::Arc,
  thread
};

use andromeda_abi::{AnHeader, AnStatus, AnStr, ABI_MAJOR, AN_OK, AN_STATUS_NOT_READY};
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

#[cfg(test)]
static HOT_UPDATE_TEST_MODULES: std::sync::OnceLock<std::sync::Mutex<HashMap<String, LoadedModule>>> =
  std::sync::OnceLock::new();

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
  if adapter {
    operation()
  } else {
    with_lifecycle_event(operation)
  }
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
  process_hot_updates();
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
  process_all_pending_enables();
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
    requests.sort_by(|left, right| {
      left
        .0
        .cmp(&right.0)
        .then_with(|| (left.1 as u8).cmp(&(right.1 as u8)))
        .then_with(|| left.2.cmp(&right.2))
    });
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
      .then_with(|| left.2.cmp(&right.2))
  });
  for (id, action, session_id) in requests {
    let Some(record) = take_plugin(&id) else { continue };
    if record.lifecycle != Lifecycle::Active || record.session.is_revoked() || record.session.id != session_id {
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

/// Advance resident replacement state without ever waiting on the package
/// worker.  The only operations which can call plugin code are performed in
/// this function, on the render owner.  In particular, the worker is started
/// only after `normal_stop` has completed and the revoked old session reports
/// quiescence.
fn process_hot_updates() {
  if {
    let manager = lock_manager();
    manager.handoff_fence.is_some() || manager.handoff_progress.is_some()
  } {
    // Lifecycle owner rebinding has priority over replacement.  In particular,
    // never poll or activate a transition whose old generation is mid-handoff.
    return;
  }
  let invalid = {
    let manager = lock_manager();
    manager
      .hot_updates
      .iter()
      .filter_map(|(id, transition)| transition.selection_invalid.then_some(id.clone()))
      .collect::<Vec<_>>()
  };
  for id in invalid {
    abort_hot_update_with_restart(&id, "active package selection changed during replacement");
  }
  let ready = {
    let mut manager = lock_manager();
    manager.hot_update_ready.drain(..).collect::<Vec<_>>()
  };
  for HotUpdateArtifact {
    id,
    source,
    module,
    selection_current
  } in ready
  {
    let failure = module.as_ref().err().cloned();
    let accepted = {
      let mut manager = lock_manager();
      manager.hot_updates.get_mut(&id).is_some_and(|transition| {
        if !matches!(transition.phase, HotUpdatePhase::Staging) ||
          !same_exact_source(&transition.request.source, &source)
        {
          return false;
        }
        transition.phase = match module {
          Ok(module) if selection_current => HotUpdatePhase::Ready(module),
          Ok(_) | Err(_) => HotUpdatePhase::Staging
        };
        true
      })
    };
    if !accepted {
      continue;
    }
    if let Some(error) = failure {
      finish_hot_update(id, format!("replacement DLL could not be loaded: {error}"));
    } else if !selection_current {
      abort_hot_update_with_restart(&id, "selected package changed before replacement activation");
    }
  }

  let ids = lock_manager().hot_updates.keys().cloned().collect::<Vec<_>>();
  for id in ids {
    advance_hot_update(&id);
  }
}

fn advance_hot_update(id: &str) {
  let phase = {
    let manager = lock_manager();
    manager.hot_updates.get(id).map(|transition| match transition.phase {
      HotUpdatePhase::StopPending => 0u8,
      HotUpdatePhase::Quiescing => 1,
      HotUpdatePhase::Staging => 2,
      HotUpdatePhase::Ready(_) => 3,
      HotUpdatePhase::Activating => 4
    })
  };
  match phase {
    Some(0) => hot_update_stop(id),
    Some(1) => hot_update_quiesce(id),
    Some(2) => {}
    Some(3) => hot_update_activate(id),
    Some(_) => {}
    None => {}
  }
}

fn hot_update_stop(id: &str) {
  let blocked = {
    let manager = lock_manager();
    manager.hot_updates.contains_key(id) && has_active_or_pending_dependents(id, &manager)
  };
  if blocked {
    let inventory_key = lock_manager()
      .hot_updates
      .get(id)
      .map(|transition| transition.request.inventory_key.clone());
    finish_hot_update(
      id.to_string(),
      "active or pending dependent appeared before hot replacement stop".to_string()
    );
    if let Some(inventory_key) = inventory_key {
      mark_restart_required(
        id,
        &inventory_key,
        "active or pending dependent appeared; restart required".to_string()
      );
    }
    return;
  }
  let (record, held_after_partial_stop) = {
    let mut manager = lock_manager();
    let held = manager
      .hot_updates
      .get_mut(id)
      .and_then(|transition| transition.old.take());
    match held {
      Some(record) => (Some(record), true),
      None => (manager.plugins.remove(id), false)
    }
  };
  let Some(record) = record else {
    finish_hot_update(
      id.to_string(),
      "resident plugin disappeared before hot replacement stop".to_string()
    );
    return;
  };
  let expected = lock_manager()
    .hot_updates
    .get(id)
    .map(|transition| transition.request.old_session_id);
  if (!held_after_partial_stop && expected != Some(record.session.id)) ||
    !matches!(record.lifecycle, Lifecycle::Active | Lifecycle::Draining)
  {
    insert_record(record);
    finish_hot_update(
      id.to_string(),
      "resident plugin generation changed before hot replacement stop".to_string()
    );
    return;
  }
  if has_active_or_pending_dependents(id, &lock_manager()) {
    insert_record(record);
    finish_hot_update(
      id.to_string(),
      "active or pending dependent appeared before hot replacement stop".to_string()
    );
    return;
  }
  normal_stop(record);
  let Some(stopped) = take_plugin(id) else {
    finish_hot_update(
      id.to_string(),
      "old plugin stop did not leave a resident record".to_string()
    );
    return;
  };
  if stopped.lifecycle == Lifecycle::Draining {
    let mut manager = lock_manager();
    if let Some(transition) = manager.hot_updates.get_mut(id) {
      transition.old = Some(stopped);
      transition.phase = HotUpdatePhase::StopPending;
    }
    return;
  }
  let stopped_ok = stopped.lifecycle == Lifecycle::Disabled &&
    stopped.enable_eligibility == EnableEligibility::Stopped &&
    stopped.stop_calls > 0;
  if !stopped_ok {
    insert_record(stopped);
    finish_hot_update(id.to_string(), "old plugin stop failed; restart required".to_string());
    return;
  }
  let quiescent = stopped.session.session_quiescent();
  let transition_exists = lock_manager().hot_updates.contains_key(id);
  if !transition_exists {
    insert_record(stopped);
    return;
  }
  {
    let mut manager = lock_manager();
    let transition = manager
      .hot_updates
      .get_mut(id)
      .expect("hot update transition remains reserved");
    transition.old = Some(stopped);
    transition.phase = if quiescent {
      HotUpdatePhase::Staging
    } else {
      HotUpdatePhase::Quiescing
    };
  }
  if quiescent {
    begin_hot_update_stage(id);
  }
}

fn hot_update_quiesce(id: &str) {
  let quiescent = lock_manager()
    .hot_updates
    .get(id)
    .and_then(|transition| transition.old.as_ref())
    .is_some_and(|old| old.session.session_quiescent());
  if !quiescent {
    return;
  }
  {
    let mut manager = lock_manager();
    let Some(transition) = manager.hot_updates.get_mut(id) else {
      return;
    };
    transition.phase = HotUpdatePhase::Staging;
  }
  begin_hot_update_stage(id);
}

fn begin_hot_update_stage(id: &str) {
  let (source, blocked) = {
    let manager = lock_manager();
    let Some(transition) = manager.hot_updates.get(id) else {
      return;
    };
    (
      transition.request.source.clone(),
      has_active_or_pending_dependents(id, &manager)
    )
  };
  if blocked {
    abort_hot_update_with_restart(id, "active or pending dependent appeared before artifact staging");
    return;
  }
  let selection_root = {
    let manager = lock_manager();
    manager
      .hot_updates
      .get(id)
      .map(|transition| transition.request.selection_root.clone())
      .unwrap_or_default()
  };
  let inventory_key = {
    let manager = lock_manager();
    manager
      .hot_updates
      .get(id)
      .map(|transition| transition.request.inventory_key.clone())
      .unwrap_or_default()
  };
  update_inventory(&inventory_key, PluginState::Loading, None, Some(true));
  #[cfg(test)]
  if let Some(module) = HOT_UPDATE_TEST_MODULES
    .get_or_init(|| std::sync::Mutex::new(HashMap::new()))
    .lock()
    .unwrap_or_else(|poisoned| poisoned.into_inner())
    .remove(id)
  {
    lock_manager().hot_update_ready.push_back(HotUpdateArtifact {
      id: id.to_string(),
      source,
      module: Ok(module),
      selection_current: true
    });
    return;
  }
  let id = id.to_string();
  let worker_id = id.clone();
  if let Err(error) = thread::Builder::new()
    .name("andromeda-plugin-hot-update".to_string())
    .spawn(move || {
      let before_load = selected_source_current(&selection_root, &source);
      let module = if !before_load {
        Err("active package selection changed before LoadLibrary".to_string())
      } else {
        unsafe { super::native_loader::load_module(&source.binary_path) }
          .map(|module| module)
          .map_err(|error| error.detail)
      };
      let selection_current = module.is_ok() && selected_source_current(&selection_root, &source);
      lock_manager().hot_update_ready.push_back(HotUpdateArtifact {
        id: worker_id,
        source,
        module,
        selection_current
      });
    })
  {
    finish_hot_update(id, format!("replacement worker could not start: {error}"));
  }
}

#[cfg(test)]
pub(super) fn inject_hot_update_module_for_test(id: &str, module: LoadedModule) {
  HOT_UPDATE_TEST_MODULES
    .get_or_init(|| std::sync::Mutex::new(HashMap::new()))
    .lock()
    .unwrap_or_else(|poisoned| poisoned.into_inner())
    .insert(id.to_string(), module);
}

fn abort_hot_update_with_restart(id: &str, detail: &str) {
  let transition = lock_manager().hot_updates.remove(id);
  if let Some(transition) = transition {
    let inventory_key = transition.request.inventory_key.clone();
    restore_hot_update_old(transition, detail.to_string());
    mark_restart_required(id, &inventory_key, detail.to_string());
  }
}

fn hot_update_activate(id: &str) {
  let Ok(admission_guard) = hot_update_admission().try_lock() else {
    return;
  };
  if has_active_or_pending_dependents(id, &lock_manager()) {
    abort_hot_update_with_restart(id, "active or pending dependent appeared before replacement activation");
    return;
  }
  if lock_manager()
    .hot_updates
    .get(id)
    .is_some_and(|transition| transition.selection_invalid)
  {
    abort_hot_update_with_restart(id, "selected package changed before replacement activation");
    return;
  }
  let (module, source, inventory_key, old_session_id) = {
    let mut manager = lock_manager();
    let Some(transition) = manager.hot_updates.get_mut(id) else {
      return;
    };
    let module = match std::mem::replace(&mut transition.phase, HotUpdatePhase::Activating) {
      HotUpdatePhase::Ready(module) if module._handle != 0 => module,
      phase => {
        transition.phase = phase;
        return;
      }
    };
    (
      module,
      transition.request.source.clone(),
      transition.request.inventory_key.clone(),
      transition.request.old_session_id
    )
  };
  if candidate_requires_lifecycle(&source.manifest) && LifecycleRuntime::new().bind_selected_thread() != AN_OK {
    let transition = lock_manager().hot_updates.remove(id);
    if let Some(transition) = transition {
      restore_hot_update_old(
        transition,
        "replacement lifecycle owner is not ready; restart required".to_string()
      );
    }
    return;
  }
  let session = match create_plugin_session(
    &source.manifest,
    source.manifest_path.clone(),
    source.binary_path.clone()
  ) {
    Ok(session) => session,
    Err(status) => {
      let transition = lock_manager().hot_updates.remove(id);
      if let Some(transition) = transition {
        restore_hot_update_old(
          transition,
          format!("replacement session creation failed: status {status}")
        );
      }
      return;
    }
  };
  let candidate = LoadedCandidate {
    version: source.manifest.version.clone(),
    dependencies: source.manifest.dependencies.clone(),
    manifest: source.manifest.clone(),
    module,
    session,
    inventory_key: inventory_key.clone()
  };
  // This is deliberately the ordinary activation path: it binds the fresh
  // generation to the current render owner and invokes entry/start only here.
  activate_candidate(candidate);
  let active = lock_manager()
    .plugins
    .get(id)
    .is_some_and(|record| record.lifecycle == Lifecycle::Active && record.session.id != old_session_id);
  let selection_invalid = lock_manager()
    .hot_updates
    .get(id)
    .is_some_and(|transition| transition.selection_invalid);
  let transition = lock_manager().hot_updates.remove(id);
  let Some(transition) = transition else { return };
  if active && !selection_invalid {
    retain_old_tombstone(transition, "replaced generation retained resident".to_string());
    lock_manager().activation_sources.insert(id.to_string(), source);
    return;
  }
  if active {
    if let Some(record) = take_plugin(id) {
      quarantine(
        record,
        "selected package changed during replacement activation".to_string()
      );
    }
  }
  if lock_manager().plugins.contains_key(id) {
    // Entry/start/descriptor faults are already represented by the ordinary
    // quarantine path.  Keep that new record and its module; only retire the
    // stopped old generation into the tombstone lane.
    let mut manager = lock_manager();
    if let Some(record) = manager.plugins.get_mut(id) {
      record.restart_required = true;
      record.enable_eligibility = EnableEligibility::NotEligible;
      record.inventory_state = Some(PluginState::RestartRequired);
      record.detail = Some("replacement activation failed; new generation quarantined".to_string());
    }
    manager.activation_sources.insert(id.to_string(), source.clone());
    drop(manager);
    retain_old_tombstone(
      transition,
      "replacement activation failed; new generation quarantined".to_string()
    );
    update_inventory(
      &inventory_key,
      PluginState::RestartRequired,
      Some("replacement activation failed; new generation quarantined".to_string()),
      Some(true)
    );
    return;
  }
  restore_hot_update_old(
    transition,
    "replacement activation failed; restart required".to_string()
  );
}

fn retain_old_tombstone(mut transition: HotUpdateTransition, detail: String) {
  if let Some(mut old) = transition.old.take() {
    old.lifecycle = Lifecycle::Disabled;
    old.detail = Some(detail);
    old.inventory_state = None;
    lock_manager().tombstones.push(old);
  }
}

fn restore_hot_update_old(mut transition: HotUpdateTransition, detail: String) {
  if let Some(mut old) = transition.old.take() {
    old.restart_required = true;
    old.enable_eligibility = EnableEligibility::NotEligible;
    old.inventory_state = Some(PluginState::RestartRequired);
    old.detail = Some(detail.clone());
    insert_record(old);
  }
  update_inventory(
    &transition.request.inventory_key,
    PluginState::RestartRequired,
    Some(detail),
    Some(true)
  );
}

fn finish_hot_update(id: String, detail: String) {
  let transition = lock_manager().hot_updates.remove(&id);
  if let Some(transition) = transition {
    restore_hot_update_old(transition, detail);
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
    enable_eligibility: EnableEligibility::NotEligible,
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
        match record.lifecycle {
          Lifecycle::Active | Lifecycle::Negotiated | Lifecycle::Draining => normal_stop(record),
          Lifecycle::Loaded => {
            record.session.revoke();
            insert_record(PluginRecord {
              version: record.version.clone(),
              dependencies: record.dependencies.clone(),
              lifecycle: Lifecycle::Disabled,
              enable_eligibility: EnableEligibility::NeverStarted,
              ..record
            });
          }
          // A disable request is stale for terminal records.  In particular,
          // never turn a quarantined record into an enable-eligible Disabled
          // record just because its ID was reused by a UI event.
          Lifecycle::Disabled | Lifecycle::Quarantined => insert_record(record)
        }
      }
    }
  }
}

/// Convert only explicitly eligible Disabled records back into candidates.
/// Dependency order is resolved from the queued set first, so enabling a
/// dependency and its dependent in one UI pass cannot spuriously quarantine
/// the dependent for observing a disabled dependency.
fn process_all_pending_enables() {
  let requested = {
    let mut manager = lock_manager();
    let mut requested = manager.enable_requests.drain(..).collect::<Vec<_>>();
    requested.sort();
    requested.dedup();
    requested
  };
  if requested.is_empty() {
    return;
  }

  let request_set = requested.iter().cloned().collect::<HashSet<_>>();
  let mut ordered = Vec::with_capacity(requested.len());
  let mut visiting = HashSet::new();
  let mut visited = HashSet::new();
  for id in &requested {
    visit_enable_dependency(id, &request_set, &mut visiting, &mut visited, &mut ordered);
  }
  for id in ordered {
    let Some(record) = take_plugin(&id) else { continue };
    if !enable_eligible(&record) {
      // A request can become stale between enqueue and the render owner pass.
      // Keep the authoritative terminal record and discard only the request.
      insert_record(record);
      continue;
    }
    let Some(source) = lock_manager().activation_sources.get(&id).cloned() else {
      insert_record(record);
      continue;
    };
    if dependency_satisfied(&record.dependencies, &lock_manager().plugins).is_err() {
      // Dependencies are explicit: do not turn a safe Disabled record into a
      // failure merely because its dependency was not enabled in this pass.
      insert_record(record);
      continue;
    }
    let session = match create_plugin_session(
      &source.manifest,
      source.manifest_path.clone(),
      source.binary_path.clone()
    ) {
      Ok(session) => session,
      Err(status) => {
        insert_record(record);
        log_message(format!(
          "plugin {id} enable deferred; session creation failed: status {status}"
        ));
        continue;
      }
    };
    let candidate = LoadedCandidate {
      manifest: source.manifest,
      module: record.module,
      session,
      inventory_key: record.inventory_key,
      version: record.version,
      dependencies: record.dependencies
    };
    activate_candidate(candidate);
  }
}

fn visit_enable_dependency(
  id: &str,
  requested: &HashSet<String>,
  visiting: &mut HashSet<String>,
  visited: &mut HashSet<String>,
  ordered: &mut Vec<String>
) {
  if visited.contains(id) || !visiting.insert(id.to_string()) {
    return;
  }
  let dependencies = lock_manager()
    .plugins
    .get(id)
    .map(|record| record.dependencies.keys().cloned().collect::<Vec<_>>())
    .unwrap_or_default();
  for dependency in dependencies {
    if requested.contains(&dependency) {
      visit_enable_dependency(&dependency, requested, visiting, visited, ordered);
    }
  }
  visiting.remove(id);
  visited.insert(id.to_string());
  ordered.push(id.to_string());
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
  match record.session.begin_service_drain() {
    Ok(()) => {}
    Err(andromeda_abi::AN_STATUS_NOT_READY) => {
      record.detail = Some("disable pending; waiting for service admission close".to_string());
      insert_record(record);
      return;
    }
    Err(status) => {
      record.inventory_state = Some(PluginState::Failed);
      quarantine(
        record,
        format!("service admission close failed before stop: status {status}")
      );
      return;
    }
  }
  // A native callback may already own this plugin's userdata. Do not call stop
  // concurrently, and never wait for it on the render/game thread. Poll later.
  if !record.session.session_quiescent() {
    record.detail = Some("disable pending; waiting for admitted service calls".to_string());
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
      record.enable_eligibility = EnableEligibility::NotEligible;
      record.restart_required = true;
    } else {
      record.enable_eligibility = EnableEligibility::Stopped;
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
    enable_eligibility: EnableEligibility::NotEligible,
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
    record.enable_eligibility = EnableEligibility::NeverStarted;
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
    record.enable_eligibility = EnableEligibility::NotEligible;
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
  if let Some(attachment) = &record.session.optional_attachment {
    let status = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
      attachment.activate_session(record.session.id)
    }))
    .unwrap_or(andromeda_abi::AN_STATUS_FAULT);
    if status != AN_OK {
      // Optional capability activation is capability-local.  Close it before
      // continuing.  A close failure is not local-safe: retain the owner and
      // quarantine without ever calling plugin stop.
      if let Err(close_status) = record.session.close_optional_attachment() {
        record.inventory_state = Some(PluginState::Failed);
        quarantine(
          record,
          format!("optional adapter activation failed and close was not confirmed: status {close_status}")
        );
        return;
      }
      log_message(format!(
        "optional adapter attachment activation failed for plugin {}: status {status}; continuing without it",
        record.id
      ));
    }
  }
  // Optional activation may synchronously revoke this session or enqueue a
  // disable.  Do not publish Active until both conditions are rechecked.
  process_all_pending_disables();
  reconcile_dependency_health();
  if record.session.is_revoked() {
    quarantine(
      record,
      "session revoked during optional activation; activation blocked".to_string()
    );
    return;
  }
  if consume_disable_request(&id) {
    normal_stop(record);
    return;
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
  if record.session.is_revoked() {
    quarantine(record, "session revoked before active publication".to_string());
    return;
  }
  if consume_disable_request(&id) {
    normal_stop(record);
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
