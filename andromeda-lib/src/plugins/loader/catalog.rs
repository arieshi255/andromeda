use std::thread::ThreadId;

use crate::util::log;

use super::super::inventory::{PluginState, PluginView};
use super::model::*;

pub fn installed_plugins() -> Vec<PluginView> {
  let mut views = lock_manager().inventory.values().cloned().collect::<Vec<_>>();
  views.sort_by(|left, right| left.id.cmp(&right.id).then_with(|| left.name.cmp(&right.name)));
  views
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

  let (accepted, revoked_sessions) = {
    let mut manager = lock_manager();
    if manager.render_owner != Some(previous) {
      (false, Vec::new())
    } else {
      manager.render_owner = Some(replacement);
      manager.restart_notice_pending = true;
      manager.render_owner_restart_latched = true;
      let mut sessions_to_revoke = Vec::new();
      let mut inventory_updates = Vec::new();
      for record in manager.plugins.values_mut() {
        if record.lifecycle == Lifecycle::Active || record.lifecycle == Lifecycle::Negotiated {
          record.lifecycle = Lifecycle::Quarantined;
          record.restart_required = true;
          record.detail = Some("render owner changed; restart required".to_string());
          inventory_updates.push((
            record.inventory_key.clone(),
            record.detail.clone(),
            record.module._handle != 0
          ));
          sessions_to_revoke.push(record.session.clone());
        }
      }
      for (key, detail, resident) in inventory_updates {
        if let Some(view) = manager.inventory.get_mut(&key) {
          view.state = PluginState::RestartRequired;
          view.detail = detail;
          view.resident = resident;
        }
      }
      let sessions = lock_sessions();
      for session in sessions.values() {
        if session.owned_by(previous) {
          sessions_to_revoke.push(session.clone());
        }
      }
      (true, sessions_to_revoke)
    }
  };

  let mut revoked_ids = std::collections::HashSet::new();
  for session in revoked_sessions {
    if revoked_ids.insert(session.id) {
      session.revoke();
    }
  }

  if !accepted {
    log_message(format!(
      "ignored render owner change from {previous:?}; current owner differs"
    ));
  }
}

pub(super) fn log_message(message: impl AsRef<str>) {
  log(&format!("[plugins] {}", message.as_ref()));
}
