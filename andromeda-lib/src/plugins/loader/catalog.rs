use andromeda_common::lifecycle::LifecycleRuntime;
use std::thread::ThreadId;

use crate::util::log;

use super::super::inventory::{PluginState, PluginView};
use super::model::*;

pub fn installed_plugins() -> Vec<PluginView> {
  let mut views = lock_manager().inventory.values().cloned().collect::<Vec<_>>();
  views.sort_by(|left, right| left.id.cmp(&right.id).then_with(|| left.name.cmp(&right.name)));
  views
}

/// Directory/selection failures describe discovery, not an installed plugin.
pub(crate) fn discovery_error() -> Option<String> {
  lock_manager().discovery_error.clone()
}

pub(super) fn add_inventory(key: String, view: PluginView) {
  lock_manager().inventory.insert(key, view);
}

pub(super) fn update_inventory(key: &str, state: PluginState, detail: Option<String>, resident: Option<bool>) {
  let mut manager = lock_manager();
  if let Some(view) = manager.inventory.get_mut(key) {
    view.state = state;
    view.detail = detail;
    if let Some(resident) = resident {
      view.resident = resident;
    }
  }
}

pub(super) fn update_inventory_from_record(record: &PluginRecord) {
  let state = if let Some(state) = record.inventory_state.clone() {
    state
  } else if record.restart_required {
    PluginState::RestartRequired
  } else {
    match record.lifecycle {
      Lifecycle::Active | Lifecycle::Draining => PluginState::Loaded,
      Lifecycle::Quarantined => PluginState::Quarantined,
      Lifecycle::Disabled => PluginState::Unloaded,
      Lifecycle::Loaded | Lifecycle::Negotiated => PluginState::Loading
    }
  };
  update_inventory(
    &record.inventory_key,
    state,
    record.detail.clone(),
    Some(record.module._handle != 0)
  );
  if let Some(view) = lock_manager().inventory.get_mut(&record.inventory_key) {
    view.has_main_ui = record.has_main_ui;
    view.has_config_ui = record.has_config_ui;
  }
}

pub(crate) fn notify_render_owner_change(previous: ThreadId, replacement: ThreadId) {
  if previous == replacement {
    return;
  }

  super::render_lane::defer(previous, replacement);
  let Some(_lane) = super::render_lane::try_enter() else {
    log_message("render owner change deferred until the render lane drains");
    return;
  };
  let _ = apply_pending_render_owner_changes();
}

pub(super) fn apply_pending_render_owner_changes() -> bool {
  loop {
    let Some((previous, replacement)) = super::render_lane::peek() else {
      return true;
    };
    let (owner, fenced) = {
      let manager = lock_manager();
      (
        manager.render_owner,
        manager.handoff_fence == Some((previous, replacement))
      )
    };
    if owner != Some(previous) {
      if fenced {
        log_message("render owner handoff remains fenced while its queued transaction is inconsistent");
        return false;
      }
      let _ = super::render_lane::discard_stale(previous, replacement);
      log_message(format!(
        "discarded stale render owner observation from {previous:?} to {replacement:?}"
      ));
      continue;
    }
    if !complete_render_owner_change(previous, replacement) {
      return false;
    }
    if !super::render_lane::commit(previous, replacement) {
      let mut manager = lock_manager();
      manager.handoff_fence = Some((previous, replacement));
      log_message("render owner queue changed during commit; callbacks remain fenced");
      return false;
    }
    let mut manager = lock_manager();
    if manager.handoff_fence == Some((previous, replacement)) {
      manager.handoff_fence = None;
    }
    manager.handoff_progress = None;
  }
}

fn rebind_lifecycle_owner(previous: ThreadId, replacement: ThreadId) -> andromeda_abi::AnStatus {
  let lifecycle_is_in_use = {
    let manager = lock_manager();
    manager.plugins.values().any(|record| {
      matches!(
        record.lifecycle,
        Lifecycle::Active | Lifecycle::Negotiated | Lifecycle::Draining
      ) && (record.session.lifecycle_interest() || record.session.event_drain.is_some())
    }) || manager.hot_updates.values().any(|transition| {
      transition.old.as_ref().is_some_and(|record| {
        matches!(
          record.lifecycle,
          Lifecycle::Active | Lifecycle::Negotiated | Lifecycle::Draining
        ) && (record.session.lifecycle_interest() || record.session.event_drain.is_some())
      })
    })
  };
  if !lifecycle_is_in_use {
    return andromeda_abi::AN_OK;
  }
  let status = LifecycleRuntime::new().rebind_selected_thread(previous, replacement);
  if status == andromeda_abi::AN_STATUS_NOT_READY {
    // A prior fenced attempt may have completed the lifecycle half already.
    // Treat that exact state as idempotent while preserving all other
    // not-ready failures (notably an active dispatch).
    LifecycleRuntime::new().rebind_selected_thread(replacement, replacement)
  } else {
    status
  }
}

/// Apply one serialized owner change.  The caller holds the exclusive render
/// lane, so no plugin callback can overlap rebinding or fencing.
pub(super) fn complete_render_owner_change(previous: ThreadId, replacement: ThreadId) -> bool {
  if lock_manager().render_owner != Some(previous) {
    log_message(format!(
      "ignored render owner change from {previous:?}; current owner differs"
    ));
    return false;
  }
  let mut progress = {
    let mut manager = lock_manager();
    match manager.handoff_progress.take() {
      Some(progress) if progress.previous == previous && progress.replacement == replacement => progress,
      _ => HandoffProgress {
        previous,
        replacement,
        lifecycle_rebound: false,
        rebound_sessions: std::collections::HashSet::new()
      }
    }
  };
  if !progress.lifecycle_rebound {
    let lifecycle_status = rebind_lifecycle_owner(previous, replacement);
    if lifecycle_status != andromeda_abi::AN_OK {
      lock_manager().handoff_progress = Some(progress);
      log_message(format!(
        "render owner change deferred; lifecycle rebind status {lifecycle_status}"
      ));
      return false;
    }
    progress.lifecycle_rebound = true;
  }
  let (resident_sessions, revoked_sessions) = {
    let mut manager = lock_manager();
    if manager.render_owner != Some(previous) {
      (Vec::new(), Vec::new())
    } else {
      let mut sessions_to_revoke = Vec::new();
      let mut resident_ids = std::collections::HashSet::new();
      let mut resident_sessions = Vec::new();
      for record in manager.plugins.values_mut() {
        if matches!(record.lifecycle, Lifecycle::Active | Lifecycle::Negotiated) {
          if !record.session.is_revoked() {
            resident_sessions.push(record.session.clone());
            resident_ids.insert(record.session.id);
          } else {
            sessions_to_revoke.push(record.session.clone());
          }
        } else if record.lifecycle == Lifecycle::Draining && !record.session.is_revoked() {
          // Draining is terminal admission, not resurrection. Retain the
          // session so the existing nonblocking close protocol can complete
          // and invoke stop exactly once on the replacement owner.
          resident_sessions.push(record.session.clone());
          resident_ids.insert(record.session.id);
        }
      }
      for transition in manager.hot_updates.values() {
        if let Some(record) = &transition.old {
          if !record.session.is_revoked() &&
            matches!(
              record.lifecycle,
              Lifecycle::Active | Lifecycle::Negotiated | Lifecycle::Draining
            )
          {
            resident_ids.insert(record.session.id);
            resident_sessions.push(record.session.clone());
          }
        }
      }
      let sessions = lock_sessions();
      for session in sessions.values() {
        if session.owned_by(previous) && !resident_ids.contains(&session.id) {
          sessions_to_revoke.push(session.clone());
        }
      }
      (resident_sessions, sessions_to_revoke)
    }
  };

  if resident_sessions.is_empty() && lock_manager().render_owner != Some(previous) {
    lock_manager().handoff_fence = Some((previous, replacement));
    log_message(format!(
      "ignored render owner change from {previous:?}; current owner differs"
    ));
    return false;
  }

  for session in &resident_sessions {
    if progress.rebound_sessions.contains(&session.id) {
      continue;
    }
    let status = session.rebind_services(previous, replacement);
    if status != andromeda_abi::AN_OK {
      lock_manager().handoff_progress = Some(progress);
      lock_manager().handoff_fence = Some((previous, replacement));
      log_message(format!("render owner change deferred; service rebind status {status}"));
      return false;
    }
    progress.rebound_sessions.insert(session.id);
  }

  lock_manager().handoff_progress = Some(progress);

  let accepted = {
    let mut manager = lock_manager();
    if manager.render_owner != Some(previous) {
      false
    } else {
      manager.render_owner = Some(replacement);
      manager.restart_notice_pending = true;
      for session in &resident_sessions {
        session.bind_owner(replacement);
      }
      true
    }
  };
  if !accepted {
    lock_manager().handoff_fence = Some((previous, replacement));
    log_message("render owner changed during transaction; callbacks remain fenced");
    return false;
  }

  let mut revoked_ids = std::collections::HashSet::new();
  for session in revoked_sessions {
    if revoked_ids.insert(session.id) {
      session.revoke();
    }
  }

  accepted
}

pub(super) fn log_message(message: impl AsRef<str>) {
  log(&format!("[plugins] {}", message.as_ref()));
}
