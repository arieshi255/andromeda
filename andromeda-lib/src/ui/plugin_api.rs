//! Host implementation of the canonical, token-only UI ABI.

use std::{
  cell::RefCell,
  collections::HashSet,
  ffi::c_void,
  panic::{AssertUnwindSafe, catch_unwind},
  rc::Rc,
  sync::atomic::{AtomicU64, Ordering},
  thread::ThreadId
};

use andromeda_abi::{
  AN_OK, AN_STATUS_BUFFER_TOO_SMALL, AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_NOT_READY, AN_STATUS_STALE,
  AN_UI_WINDOW_NO_CLOSE_BUTTON, AN_UI_WINDOW_NO_TITLE_BAR, AnHeader, AnStatus, AnStr, AnUiCloseFn, AnUiInputTextFn,
  AnUiPanelExFn, AnUiScopeFn, AnUiV1
};

const MAX_STRING: u64 = 64 * 1024;
const MAX_DEPTH: u32 = 32;
const MAX_WINDOWS: usize = 1024;
static NEXT_TOKEN: AtomicU64 = AtomicU64::new(1);

fn legacy_window_state_id() -> egui::Id {
  egui::Id::new("andromeda.legacy.window_state")
}

#[derive(Clone, Default)]
struct LegacyWindowBucket {
  states: std::collections::HashMap<(u64, Vec<u64>), bool>
}

fn legacy_window_state(
  context: &egui::Context,
  session: u64,
  path: &[u64],
  value: Option<bool>
) -> Result<bool, AnStatus> {
  context.data_mut(|data| {
    let bucket = data.get_temp_mut_or_default::<LegacyWindowBucket>(legacy_window_state_id());
    let key = (session, path.to_vec());
    if let Some(state) = bucket.states.get_mut(&key) {
      if let Some(value) = value {
        *state = value;
      }
      Ok(*state)
    } else {
      if bucket.states.len() >= MAX_WINDOWS {
        return Err(AN_STATUS_NOT_READY);
      }
      let state = value.unwrap_or(true);
      bucket.states.insert(key, state);
      Ok(state)
    }
  })
}

/// Releases legacy window state after the loader has observed revoked sessions.
/// The bucket is egui-owned, so Context clones share it and dropping the
/// Context releases all retained state without a process-global lifetime map.
pub(crate) fn prune_legacy_window_states(context: &egui::Context, revoked_sessions: &[u64]) {
  if revoked_sessions.is_empty() {
    return;
  }
  context.data_mut(|data| {
    let empty = {
      let bucket = data.get_temp_mut_or_default::<LegacyWindowBucket>(legacy_window_state_id());
      bucket
        .states
        .retain(|(session, _), _| !revoked_sessions.contains(session));
      bucket.states.is_empty()
    };
    if empty {
      data.remove_temp::<LegacyWindowBucket>(legacy_window_state_id());
    }
  });
}

#[cfg(test)]
thread_local! {
  static LAST_WIDGET_RECT: RefCell<Option<egui::Rect>> = const { RefCell::new(None) };
  static LAST_WINDOW_RECT: RefCell<Option<egui::Rect>> = const { RefCell::new(None) };
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ScopeKind {
  Root,
  Ui
}

struct Entry {
  frame: u64,
  session: u64,
  thread: ThreadId,
  kind: ScopeKind,
  depth: u32,
  context: *const egui::Context,
  ui: *mut egui::Ui,
  path: Vec<u64>,
  active: bool,
  used: Rc<RefCell<HashSet<Vec<u64>>>>
}

struct Registry {
  entries: Vec<(u64, Entry)>,
  sessions: Vec<u64>
}

thread_local! {
  static REGISTRY: RefCell<Registry> = const { RefCell::new(Registry { entries: Vec::new(), sessions: Vec::new() }) };
}

pub(crate) static TABLE: AnUiV1 = AnUiV1 {
  header: AnHeader {
    struct_size: std::mem::size_of::<AnUiV1>() as u32,
    major: 1,
    minor: 1
  },
  panel: Some(panel),
  label: Some(label),
  button: Some(button),
  checkbox: Some(checkbox),
  slider_f32: Some(slider_f32),
  panel_ex: Some(panel_ex),
  input_text: Some(input_text)
};

#[cfg(test)]
pub(crate) mod test_support {
  use super::{AnStr, AnUiScopeFn, TABLE, with_scope};
  use crate::platform::win32;
  use crate::plugins::{CallbackKind, with_callback_scope};
  use crate::ui::input;
  use egui::{Context, RawInput};
  use std::ffi::c_void;

  pub(crate) fn draw_panel_with_input(
    context: &Context,
    callback: AnUiScopeFn,
    state: *mut c_void,
    mut raw_input: RawInput
  ) {
    raw_input.screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0)));
    raw_input.time = Some(1.0);
    input::begin_frame();
    context.run(raw_input, |context| {
      with_callback_scope(44, CallbackKind::Frame, || {
        with_scope(context, 44, |frame, root| {
          let title = AnStr {
            ptr: b"Panel".as_ptr(),
            len: 5
          };
          assert_eq!(
            unsafe { (TABLE.panel.unwrap())(frame, root, 1, title, Some(callback), state) },
            super::AN_OK
          );
        })
      });
    });
    let frame_input = input::finish_frame(context);
    let (hwnd, generation) = win32::bind_test_target();
    win32::publish_interactive_snapshot(hwnd, generation, 1.0, &frame_input.regions, frame_input.wants_keyboard);
  }

  pub(crate) fn draw_keyboard_fixture(
    context: &Context,
    text: &mut String,
    mut raw_input: RawInput,
    request_focus: bool
  ) -> egui::Rect {
    raw_input.screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0)));
    raw_input.time = Some(1.0);
    let mut text_rect = egui::Rect::NOTHING;
    input::begin_frame();
    context.run(raw_input, |context| {
      let response = egui::Window::new("Keyboard fixture").show(context, |ui| {
        let response = ui.text_edit_singleline(text);
        if request_focus {
          response.request_focus();
        }
        text_rect = response.rect;
      });
      if let Some(response) = response {
        input::record_interactive_rect(response.response.rect);
      }
      input::record_interactive_rect(text_rect);
    });
    let frame_input = input::finish_frame(context);
    let (hwnd, generation) = win32::bind_test_target();
    win32::publish_interactive_snapshot(hwnd, generation, 1.0, &frame_input.regions, frame_input.wants_keyboard);
    text_rect
  }

  pub(crate) fn last_widget_rect() -> Option<egui::Rect> {
    super::LAST_WIDGET_RECT.with(|rect| *rect.borrow())
  }

  pub(crate) fn last_window_rect() -> Option<egui::Rect> {
    super::LAST_WINDOW_RECT.with(|rect| *rect.borrow())
  }
}

fn next_token() -> u64 {
  loop {
    let value = NEXT_TOKEN.fetch_add(1, Ordering::Relaxed);
    if value != 0 {
      return value;
    }
  }
}

fn current_session(registry: &Registry) -> Option<u64> {
  registry.sessions.last().copied()
}

fn copy_text(value: AnStr) -> Result<String, AnStatus> {
  if value.len > MAX_STRING || (value.len != 0 && value.ptr.is_null()) {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  if value.len == 0 {
    return Ok(String::new());
  }
  let bytes = unsafe { std::slice::from_raw_parts(value.ptr, value.len as usize) };
  String::from_utf8(bytes.to_vec()).map_err(|_| AN_STATUS_INVALID_ARGUMENT)
}

fn lookup(frame: u64, scope: u64) -> Result<Entry, AnStatus> {
  REGISTRY.with(|registry| {
    let registry = registry.borrow();
    let session = current_session(&registry).ok_or(AN_STATUS_STALE)?;
    if !crate::plugins::ui_callback_authorized(session) {
      return Err(AN_STATUS_STALE);
    }
    let (_, entry) = registry
      .entries
      .iter()
      .find(|(token, entry)| {
        *token == scope &&
          entry.frame == frame &&
          entry.session == session &&
          entry.thread == std::thread::current().id() &&
          entry.active
      })
      .ok_or(AN_STATUS_STALE)?;
    Ok(Entry {
      frame: entry.frame,
      session: entry.session,
      thread: entry.thread,
      kind: entry.kind,
      depth: entry.depth,
      context: entry.context,
      ui: entry.ui,
      path: entry.path.clone(),
      active: entry.active,
      used: entry.used.clone()
    })
  })
}

fn widget_id(entry: &Entry, raw_id: u64) -> Result<egui::Id, AnStatus> {
  if raw_id == 0 {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  let mut used = entry.used.borrow_mut();
  let mut full_path = entry.path.clone();
  full_path.push(raw_id);
  if !used.insert(full_path.clone()) {
    log::debug!("duplicate UI id {} in session {}", raw_id, entry.session);
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  Ok(egui::Id::new((entry.session, full_path)))
}

struct ScopeGuard {
  frame: u64,
  token: u64,
  parent: Option<u64>
}
impl Drop for ScopeGuard {
  fn drop(&mut self) {
    REGISTRY.with(|registry| {
      let mut registry = registry.borrow_mut();
      registry.entries.retain(|(token, _)| *token != self.token);
      if let Some(parent) = self.parent &&
        let Some((_, entry)) = registry
          .entries
          .iter_mut()
          .find(|(token, entry)| *token == parent && entry.frame == self.frame)
      {
        entry.active = true;
      }
    });
  }
}

struct FrameGuard {
  frame: u64,
  session: u64
}
impl Drop for FrameGuard {
  fn drop(&mut self) {
    REGISTRY.with(|registry| {
      let mut registry = registry.borrow_mut();
      registry.entries.retain(|(_, entry)| entry.frame != self.frame);
      if registry.sessions.last().copied() == Some(self.session) {
        registry.sessions.pop();
      }
    });
  }
}

fn create_scope(
  frame: u64,
  session: u64,
  kind: ScopeKind,
  depth: u32,
  context: *const egui::Context,
  ui: *mut egui::Ui,
  path: Vec<u64>,
  used: Rc<RefCell<HashSet<Vec<u64>>>>,
  parent: Option<u64>
) -> Result<(u64, ScopeGuard), AnStatus> {
  if depth > MAX_DEPTH {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  let token = next_token();
  REGISTRY.with(|registry| {
    registry.borrow_mut().entries.push((
      token,
      Entry {
        frame,
        session,
        thread: std::thread::current().id(),
        kind,
        depth,
        context,
        ui,
        path,
        active: true,
        used
      }
    ));
  });
  Ok((token, ScopeGuard { frame, token, parent }))
}

/// Opens one root frame. The registry and every raw `Ui` pointer are cleaned up by
/// guards even when a Rust callback unwinds.
pub(crate) fn with_scope<R>(context: &egui::Context, session: u64, callback: impl FnOnce(u64, u64) -> R) -> R {
  let frame = next_token();
  let frame_guard = FrameGuard { frame, session };
  let used = Rc::new(RefCell::new(HashSet::new()));
  REGISTRY.with(|registry| registry.borrow_mut().sessions.push(session));
  let (root, guard) = create_scope(
    frame,
    session,
    ScopeKind::Root,
    0,
    context,
    std::ptr::null_mut(),
    Vec::new(),
    used,
    None
  )
  .expect("root scope allocation");
  let result = callback(frame, root);
  drop(guard);
  drop(frame_guard);
  result
}

fn invoke(body: AnUiScopeFn, frame: u64, scope: u64, user: *mut c_void) -> AnStatus {
  catch_unwind(AssertUnwindSafe(|| unsafe { body(frame, scope, user) })).unwrap_or(AN_STATUS_FAULT)
}

fn protect(callback: impl FnOnce() -> AnStatus) -> AnStatus {
  catch_unwind(AssertUnwindSafe(callback)).unwrap_or(AN_STATUS_FAULT)
}

unsafe extern "C" fn panel(
  frame: u64,
  scope: u64,
  raw_id: u64,
  raw_title: AnStr,
  body: Option<AnUiScopeFn>,
  user: *mut c_void
) -> AnStatus {
  protect(|| unsafe { panel_impl(frame, scope, raw_id, raw_title, body, user) })
}

unsafe extern "C" fn panel_ex(
  frame: u64,
  scope: u64,
  raw_id: u64,
  raw_title: AnStr,
  options: u32,
  is_open: *mut u8,
  body: Option<AnUiScopeFn>,
  user: *mut c_void,
  on_close: Option<AnUiCloseFn>,
  close_user: *mut c_void
) -> AnStatus {
  if is_open.is_null() || options & !(AN_UI_WINDOW_NO_CLOSE_BUTTON | AN_UI_WINDOW_NO_TITLE_BAR) != 0 {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  protect(|| unsafe {
    panel_impl_ex(
      frame, scope, raw_id, raw_title, options, is_open, body, user, on_close, close_user
    )
  })
}

unsafe fn panel_impl(
  frame: u64,
  scope: u64,
  raw_id: u64,
  raw_title: AnStr,
  body: Option<AnUiScopeFn>,
  user: *mut c_void
) -> AnStatus {
  unsafe {
    panel_impl_ex(
      frame,
      scope,
      raw_id,
      raw_title,
      0,
      std::ptr::null_mut(),
      body,
      user,
      None,
      std::ptr::null_mut()
    )
  }
}

unsafe fn panel_impl_ex(
  frame: u64,
  scope: u64,
  raw_id: u64,
  raw_title: AnStr,
  options: u32,
  is_open: *mut u8,
  body: Option<AnUiScopeFn>,
  user: *mut c_void,
  on_close: Option<AnUiCloseFn>,
  close_user: *mut c_void
) -> AnStatus {
  if options & !(AN_UI_WINDOW_NO_CLOSE_BUTTON | AN_UI_WINDOW_NO_TITLE_BAR) != 0 {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  if !is_open.is_null() && unsafe { *is_open > 1 } {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  let Some(body) = body else {
    return AN_STATUS_INVALID_ARGUMENT;
  };
  let Ok(parent) = lookup(frame, scope) else {
    return AN_STATUS_STALE;
  };
  let Ok(title) = copy_text(raw_title) else {
    return AN_STATUS_INVALID_ARGUMENT;
  };
  let Ok(id) = widget_id(&parent, raw_id) else {
    return AN_STATUS_INVALID_ARGUMENT;
  };
  let context = unsafe { &*parent.context };
  let mut window_path = parent.path.clone();
  window_path.push(raw_id);
  let (was_open, mut open) = if is_open.is_null() {
    let state = match legacy_window_state(context, parent.session, &window_path, None) {
      Ok(state) => state,
      Err(status) => return status
    };
    (state, state)
  } else {
    let open = unsafe { *is_open != 0 };
    if !open {
      return AN_OK;
    }
    (true, open)
  };
  if !open {
    return AN_OK;
  }
  let mut child_path = parent.path.clone();
  child_path.push(raw_id);
  let Ok((child, guard)) = create_scope(
    frame,
    parent.session,
    ScopeKind::Ui,
    parent.depth + 1,
    parent.context,
    std::ptr::null_mut(),
    child_path,
    Rc::new(RefCell::new(HashSet::new())),
    Some(scope)
  ) else {
    return AN_STATUS_INVALID_ARGUMENT;
  };
  REGISTRY.with(|registry| {
    let mut registry = registry.borrow_mut();
    if let Some((_, entry)) = registry.entries.iter_mut().find(|(token, _)| *token == scope) {
      entry.active = false;
    }
  });
  let mut close_transition = false;
  let result = catch_unwind(AssertUnwindSafe(|| {
    let mut status = AN_OK;
    let mut window = egui::Window::new(title).id(id);
    if options & AN_UI_WINDOW_NO_CLOSE_BUTTON == 0 {
      window = window.open(&mut open);
    }
    if options & AN_UI_WINDOW_NO_TITLE_BAR != 0 {
      window = window.title_bar(false);
    }
    let window_response = window.show(context, |ui| {
      REGISTRY.with(|registry| {
        if let Some((_, entry)) = registry
          .borrow_mut()
          .entries
          .iter_mut()
          .find(|(token, _)| *token == child)
        {
          entry.ui = ui as *mut egui::Ui;
        }
      });
      status = invoke(body, frame, child, user);
    });
    if let Some(window_response) = window_response {
      crate::ui::input::record_interactive_rect(window_response.response.rect);
      #[cfg(test)]
      LAST_WINDOW_RECT.with(|rect| *rect.borrow_mut() = Some(window_response.response.rect));
    }
    close_transition = !open && was_open;
    status
  }));
  let mut status = result.unwrap_or(AN_STATUS_FAULT);

  if is_open.is_null() {
    if let Err(sync_status) = legacy_window_state(context, parent.session, &window_path, Some(open)) &&
      status == AN_OK
    {
      status = sync_status;
    }
  } else {
    // Synchronize the caller-owned state before any close notification, including
    // when the body or notification later reports an error. The child scope is
    // still retained only until the next line; no child token or Ui pointer is
    // used after that guard is dropped.
    unsafe {
      *is_open = open as u8;
    }
  }

  drop(guard);

  if close_transition {
    if let Some(callback) = on_close {
      // The child Ui is expired here. Notify with the restored parent scope so
      // synchronous callbacks may perform root/parent panel operations, but
      // cannot accidentally use the closed window's dangling Ui pointer.
      let close_status = invoke_close(callback, frame, scope, close_user);
      if status == AN_OK {
        status = close_status;
      }
    }
  }
  status
}

fn invoke_close(callback: AnUiCloseFn, frame: u64, scope: u64, user: *mut c_void) -> AnStatus {
  catch_unwind(AssertUnwindSafe(|| unsafe { callback(frame, scope, user) })).unwrap_or(AN_STATUS_FAULT)
}

unsafe extern "C" fn label(frame: u64, scope: u64, raw: AnStr) -> AnStatus {
  protect(|| {
    let Ok(entry) = lookup(frame, scope) else {
      return AN_STATUS_STALE;
    };
    let Ok(value) = copy_text(raw) else {
      return AN_STATUS_INVALID_ARGUMENT;
    };
    if entry.kind != ScopeKind::Ui || entry.ui.is_null() {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    unsafe {
      (*entry.ui).label(value);
    }
    AN_OK
  })
}

unsafe extern "C" fn button(frame: u64, scope: u64, raw_id: u64, raw: AnStr, output: *mut u8) -> AnStatus {
  protect(|| {
    if output.is_null() {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    let Ok(entry) = lookup(frame, scope) else {
      return AN_STATUS_STALE;
    };
    let Ok(value) = copy_text(raw) else {
      return AN_STATUS_INVALID_ARGUMENT;
    };
    let Ok(id) = widget_id(&entry, raw_id) else {
      return AN_STATUS_INVALID_ARGUMENT;
    };
    if entry.kind != ScopeKind::Ui || entry.ui.is_null() {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    let response = unsafe {
      (*entry.ui)
        .scope_builder(egui::UiBuilder::new().id_salt(id), |ui| ui.button(value))
        .inner
    };
    #[cfg(test)]
    LAST_WIDGET_RECT.with(|rect| *rect.borrow_mut() = Some(response.rect));
    unsafe {
      *output = response.clicked() as u8;
    }
    AN_OK
  })
}

unsafe extern "C" fn checkbox(frame: u64, scope: u64, raw_id: u64, raw: AnStr, value: *mut u8) -> AnStatus {
  protect(|| {
    if value.is_null() {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    let Ok(entry) = lookup(frame, scope) else {
      return AN_STATUS_STALE;
    };
    let Ok(text) = copy_text(raw) else {
      return AN_STATUS_INVALID_ARGUMENT;
    };
    let Ok(id) = widget_id(&entry, raw_id) else {
      return AN_STATUS_INVALID_ARGUMENT;
    };
    if entry.kind != ScopeKind::Ui || entry.ui.is_null() {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    let mut current = unsafe { *value != 0 };
    let response = unsafe {
      (*entry.ui)
        .scope_builder(egui::UiBuilder::new().id_salt(id), |ui| ui.checkbox(&mut current, text))
        .inner
    };
    #[cfg(test)]
    LAST_WIDGET_RECT.with(|rect| *rect.borrow_mut() = Some(response.rect));
    if response.changed() {
      unsafe {
        *value = current as u8;
      }
    }
    AN_OK
  })
}

unsafe extern "C" fn slider_f32(
  frame: u64,
  scope: u64,
  raw_id: u64,
  raw: AnStr,
  value: *mut f32,
  min: f32,
  max: f32
) -> AnStatus {
  protect(|| {
    if value.is_null() || !min.is_finite() || !max.is_finite() || min > max {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    let Ok(entry) = lookup(frame, scope) else {
      return AN_STATUS_STALE;
    };
    let Ok(text) = copy_text(raw) else {
      return AN_STATUS_INVALID_ARGUMENT;
    };
    let Ok(id) = widget_id(&entry, raw_id) else {
      return AN_STATUS_INVALID_ARGUMENT;
    };
    if entry.kind != ScopeKind::Ui || entry.ui.is_null() {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    let mut current = unsafe { *value };
    if !current.is_finite() {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    let changed = unsafe {
      (*entry.ui)
        .scope_builder(egui::UiBuilder::new().id_salt(id), |ui| {
          ui.add(egui::Slider::new(&mut current, min..=max).text(text))
        })
        .inner
        .changed()
    };
    if changed {
      unsafe {
        *value = current;
      }
    }
    AN_OK
  })
}

unsafe extern "C" fn input_text(
  frame: u64,
  scope: u64,
  raw_id: u64,
  raw_label: AnStr,
  bytes: *mut u8,
  len: *mut u32,
  capacity: u32,
  changed: *mut u8
) -> AnStatus {
  protect(|| {
    // Validate every caller-owned pointer and bound before reading or writing
    // any output. A changed edit is committed atomically from the ABI's point
    // of view: an over-capacity result leaves all caller outputs untouched.
    if len.is_null() || changed.is_null() || capacity as u64 > MAX_STRING {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    let input_len = unsafe { *len };
    if input_len > capacity || (capacity != 0 && bytes.is_null()) {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    let Ok(entry) = lookup(frame, scope) else {
      return AN_STATUS_STALE;
    };
    let Ok(label) = copy_text(raw_label) else {
      return AN_STATUS_INVALID_ARGUMENT;
    };
    let initial = if input_len == 0 {
      String::new()
    } else {
      let source = unsafe { std::slice::from_raw_parts(bytes, input_len as usize) };
      let Ok(source) = std::str::from_utf8(source) else {
        return AN_STATUS_INVALID_ARGUMENT;
      };
      source.to_owned()
    };
    let Ok(id) = widget_id(&entry, raw_id) else {
      return AN_STATUS_INVALID_ARGUMENT;
    };
    if entry.kind != ScopeKind::Ui || entry.ui.is_null() {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    let mut current = initial;
    let response = unsafe {
      (*entry.ui)
        .scope_builder(egui::UiBuilder::new().id_salt(id), |ui| {
          ui.add(egui::TextEdit::singleline(&mut current).hint_text(label))
        })
        .inner
    };
    #[cfg(test)]
    LAST_WIDGET_RECT.with(|rect| *rect.borrow_mut() = Some(response.rect));
    if response.changed() {
      let output = current.as_bytes();
      if output.len() > capacity as usize {
        return AN_STATUS_BUFFER_TOO_SMALL;
      }
      if !output.is_empty() {
        unsafe {
          std::ptr::copy_nonoverlapping(output.as_ptr(), bytes, output.len());
        }
      }
      unsafe {
        *len = output.len() as u32;
        *changed = 1;
      }
    } else {
      unsafe {
        *changed = 0;
      }
    }
    AN_OK
  })
}

#[cfg(test)]
#[path = "plugin_theme_tests.rs"]
mod theme_tests;

#[cfg(test)]
mod tests {
  use super::*;
  use crate::plugins::{CallbackKind, with_callback_scope};
  #[derive(Default)]
  struct StaleState {
    child: u64
  }

  unsafe extern "C" fn body(frame: u64, scope: u64, user: *mut c_void) -> AnStatus {
    unsafe {
      (*(user as *mut StaleState)).child = scope;
    }
    let text = AnStr {
      ptr: b"button".as_ptr(),
      len: 6
    };
    let mut clicked = 0;
    assert_eq!(unsafe { (TABLE.label.unwrap())(frame, scope, text) }, AN_OK);
    assert_eq!(
      unsafe { (TABLE.button.unwrap())(frame, scope, 2, text, &mut clicked) },
      AN_OK
    );
    AN_OK
  }

  #[derive(Default)]
  struct ClickState {
    clicked: u8,
    checked: u8
  }

  #[derive(Default)]
  struct CloseState {
    body_calls: u32,
    close_calls: u32,
    callback_scope: u64,
    callback_panel_status: AnStatus,
    callback_status: AnStatus
  }

  unsafe extern "C" fn close_body(_frame: u64, _scope: u64, user: *mut c_void) -> AnStatus {
    unsafe {
      (*(user as *mut CloseState)).body_calls += 1;
    }
    AN_OK
  }

  unsafe extern "C" fn callback_panel_body(_frame: u64, _scope: u64, _user: *mut c_void) -> AnStatus {
    AN_OK
  }

  unsafe extern "C" fn close_callback(frame: u64, scope: u64, user: *mut c_void) -> AnStatus {
    let state = unsafe { &mut *(user as *mut CloseState) };
    state.close_calls += 1;
    state.callback_scope = scope;
    let title = AnStr {
      ptr: b"callback panel".as_ptr(),
      len: 14
    };
    state.callback_panel_status =
      unsafe { (TABLE.panel.unwrap())(frame, scope, 99, title, Some(callback_panel_body), user) };
    state.callback_status
  }

  unsafe extern "C" fn click_body(frame: u64, scope: u64, user: *mut c_void) -> AnStatus {
    let state = unsafe { &mut *(user as *mut ClickState) };
    let text = AnStr {
      ptr: b"button".as_ptr(),
      len: 6
    };
    unsafe { (TABLE.button.unwrap())(frame, scope, 9, text, &mut state.clicked) }
  }

  unsafe extern "C" fn checkbox_body(frame: u64, scope: u64, user: *mut c_void) -> AnStatus {
    let state = unsafe { &mut *(user as *mut ClickState) };
    let text = AnStr {
      ptr: b"check".as_ptr(),
      len: 5
    };
    unsafe { (TABLE.checkbox.unwrap())(frame, scope, 10, text, &mut state.checked) }
  }

  struct InputState {
    bytes: [u8; 64],
    len: u32,
    capacity: u32,
    changed: u8,
    status: AnStatus
  }

  unsafe extern "C" fn input_body(frame: u64, scope: u64, user: *mut c_void) -> AnStatus {
    let state = unsafe { &mut *(user as *mut InputState) };
    let label = AnStr {
      ptr: b"Presence".as_ptr(),
      len: 8
    };
    state.status = unsafe {
      (TABLE.input_text.unwrap())(
        frame,
        scope,
        11,
        label,
        state.bytes.as_mut_ptr(),
        &mut state.len,
        state.capacity,
        &mut state.changed
      )
    };
    state.status
  }

  fn draw_panel(context: &egui::Context, callback: AnUiScopeFn, state: &mut ClickState, input: egui::RawInput) {
    let mut input = input;
    input.screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0)));
    input.time = Some(1.0);
    let _ = context.run(input, |ctx| {
      with_callback_scope(44, CallbackKind::Frame, || {
        with_scope(ctx, 44, |frame, root| {
          let title = AnStr {
            ptr: b"Panel".as_ptr(),
            len: 5
          };
          assert_eq!(
            unsafe { (TABLE.panel.unwrap())(frame, root, 1, title, Some(callback), state as *mut _ as *mut c_void) },
            AN_OK
          );
        })
      });
    });
  }

  fn draw_input(context: &egui::Context, state: &mut InputState, input: egui::RawInput) {
    let mut input = input;
    input.screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0)));
    input.time = Some(1.0);
    let _ = context.run(input, |ctx| {
      with_callback_scope(45, CallbackKind::Frame, || {
        with_scope(ctx, 45, |frame, root| {
          let title = AnStr {
            ptr: b"Panel".as_ptr(),
            len: 5
          };
          let _ =
            unsafe { (TABLE.panel.unwrap())(frame, root, 1, title, Some(input_body), state as *mut _ as *mut c_void) };
        })
      });
    });
  }

  #[test]
  fn root_rejects_widgets_but_nested_scope_is_stale_after_frame() {
    let context = egui::Context::default();
    let mut saved = (0, 0);
    with_callback_scope(7, CallbackKind::Frame, || {
      with_scope(&context, 7, |frame, root| {
        saved = (frame, root);
        let value = AnStr {
          ptr: b"x".as_ptr(),
          len: 1
        };
        assert_eq!(
          unsafe { (TABLE.label.unwrap())(frame, root, value) },
          AN_STATUS_INVALID_ARGUMENT
        );
      })
    });
    let value = AnStr {
      ptr: b"x".as_ptr(),
      len: 1
    };
    assert_eq!(
      unsafe { (TABLE.label.unwrap())(saved.0, saved.1, value) },
      AN_STATUS_STALE
    );
  }

  #[test]
  fn frame_tokens_are_distinct_and_nested_depth_is_bounded() {
    let context = egui::Context::default();
    with_callback_scope(9, CallbackKind::Frame, || {
      with_scope(&context, 9, |frame, root| {
        assert_ne!(frame, root);
        assert!(
          create_scope(
            frame,
            9,
            ScopeKind::Ui,
            MAX_DEPTH + 1,
            &context,
            std::ptr::null_mut(),
            vec![1],
            Rc::new(RefCell::new(HashSet::new())),
            Some(root)
          )
          .is_err()
        );
      })
    });
  }

  #[test]
  fn legacy_state_capacity_fails_closed_without_eviction() {
    let context = egui::Context::default();
    context.data_mut(|data| data.remove_temp::<LegacyWindowBucket>(legacy_window_state_id()));
    for id in 1..=MAX_WINDOWS as u64 {
      assert_eq!(legacy_window_state(&context, 15, &[id], Some(true)), Ok(true));
    }
    assert_eq!(
      legacy_window_state(&context, 15, &[MAX_WINDOWS as u64 + 1], None),
      Err(AN_STATUS_NOT_READY)
    );
    assert_eq!(legacy_window_state(&context, 15, &[1], Some(false)), Ok(false));
    assert_eq!(
      legacy_window_state(&context, 15, &[MAX_WINDOWS as u64 + 1], None),
      Err(AN_STATUS_NOT_READY)
    );
    prune_legacy_window_states(&context, &[15]);
    assert_eq!(
      legacy_window_state(&context, 15, &[MAX_WINDOWS as u64 + 1], None),
      Ok(true)
    );
  }

  #[test]
  fn legacy_window_state_survives_context_clone_and_extended_windows_do_not_consume_quota() {
    let context = egui::Context::default();
    let clone = context.clone();
    assert_eq!(legacy_window_state(&context, 16, &[1, 2], Some(false)), Ok(false));
    assert_eq!(legacy_window_state(&clone, 16, &[1, 2], None), Ok(false));

    for id in 3..=MAX_WINDOWS as u64 + 1 {
      assert_eq!(legacy_window_state(&context, 16, &[id], Some(true)), Ok(true));
    }
    assert_eq!(
      legacy_window_state(&context, 16, &[MAX_WINDOWS as u64 + 2], None),
      Err(AN_STATUS_NOT_READY)
    );

    let mut state = CloseState::default();
    let mut open = 1;
    assert_eq!(
      draw_ex(&context, 17, &mut state, &mut open, 0, egui::RawInput::default()),
      AN_OK
    );
    assert_eq!(open, 1);
    assert_eq!(state.body_calls, 1);
  }

  #[test]
  fn legacy_close_state_survives_distinct_context_clone_wrapper() {
    let context = egui::Context::default();
    let clone = context.clone();
    let mut state = CloseState::default();
    assert_eq!(draw_legacy(&context, 18, &mut state, egui::RawInput::default()), AN_OK);
    let rect = test_support::last_window_rect().expect("legacy window response rect");
    let close = egui::pos2(rect.right() - 13.0, rect.top() + 13.0);
    let pointer = |pressed| egui::RawInput {
      events: vec![
        egui::Event::PointerMoved(close),
        egui::Event::PointerButton {
          pos: close,
          button: egui::PointerButton::Primary,
          pressed,
          modifiers: egui::Modifiers::default()
        },
      ],
      ..Default::default()
    };
    assert_eq!(
      draw_legacy(
        &clone,
        18,
        &mut state,
        egui::RawInput {
          events: vec![egui::Event::PointerMoved(close)],
          ..Default::default()
        }
      ),
      AN_OK
    );
    assert_eq!(draw_legacy(&clone, 18, &mut state, pointer(true)), AN_OK);
    assert_eq!(draw_legacy(&clone, 18, &mut state, pointer(false)), AN_OK);
    let calls = state.body_calls;
    assert_eq!(draw_legacy(&context, 18, &mut state, egui::RawInput::default()), AN_OK);
    assert_eq!(
      state.body_calls, calls,
      "closed legacy windows remain hidden across Context wrappers"
    );
  }

  #[test]
  fn real_egui_pass_paints_and_runs_nested_widget_callbacks() {
    let context = egui::Context::default();
    context.begin_pass(egui::RawInput::default());
    let mut panel_status = AN_STATUS_FAULT;
    let mut frame_token = 0;
    let mut stale_state = StaleState::default();
    with_callback_scope(11, CallbackKind::Frame, || {
      with_scope(&context, 11, |frame, root| {
        frame_token = frame;
        let title = AnStr {
          ptr: b"Panel".as_ptr(),
          len: 5
        };
        panel_status = unsafe {
          (TABLE.panel.unwrap())(
            frame,
            root,
            1,
            title,
            Some(body),
            &mut stale_state as *mut _ as *mut c_void
          )
        };
      })
    });
    let output = context.end_pass();
    assert_eq!(panel_status, AN_OK);
    assert!(!output.shapes.is_empty());
    let child = stale_state.child;
    assert_ne!(child, 0);
    let text = AnStr {
      ptr: b"stale".as_ptr(),
      len: 5
    };
    assert_eq!(
      unsafe { (TABLE.label.unwrap())(frame_token, child, text) },
      AN_STATUS_STALE
    );
  }

  #[test]
  fn token_is_stale_on_another_thread() {
    let context = egui::Context::default();
    with_callback_scope(12, CallbackKind::Frame, || {
      with_scope(&context, 12, |frame, root| {
        let (sender, receiver) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
          let text = AnStr {
            ptr: b"x".as_ptr(),
            len: 1
          };
          sender
            .send(unsafe { (TABLE.label.unwrap())(frame, root, text) })
            .unwrap();
        })
        .join()
        .unwrap();
        assert_eq!(receiver.recv().unwrap(), AN_STATUS_STALE);
      })
    });
  }

  #[test]
  fn injected_pointer_click_and_checkbox_change_are_observable() {
    let context = egui::Context::default();
    let mut state = ClickState::default();
    draw_panel(&context, click_body, &mut state, egui::RawInput::default());
    draw_panel(&context, click_body, &mut state, egui::RawInput::default());
    let rect = LAST_WIDGET_RECT.with(|rect| rect.borrow().expect("button response rect"));
    let center = rect.center();
    draw_panel(
      &context,
      click_body,
      &mut state,
      egui::RawInput {
        events: vec![
          egui::Event::PointerMoved(center),
          egui::Event::PointerButton {
            pos: center,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::default()
          },
        ],
        ..Default::default()
      }
    );
    draw_panel(
      &context,
      click_body,
      &mut state,
      egui::RawInput {
        events: vec![
          egui::Event::PointerMoved(center),
          egui::Event::PointerButton {
            pos: center,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::default()
          },
        ],
        ..Default::default()
      }
    );
    assert_eq!(state.clicked, 1);

    state.checked = 0;
    draw_panel(&context, checkbox_body, &mut state, egui::RawInput::default());
    let rect = LAST_WIDGET_RECT.with(|rect| rect.borrow().expect("checkbox response rect"));
    let center = rect.center();
    draw_panel(
      &context,
      checkbox_body,
      &mut state,
      egui::RawInput {
        events: vec![
          egui::Event::PointerMoved(center),
          egui::Event::PointerButton {
            pos: center,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::default()
          },
          egui::Event::PointerButton {
            pos: center,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::default()
          },
        ],
        ..Default::default()
      }
    );
    assert_eq!(state.checked, 1);
  }

  #[test]
  fn input_text_edit_is_observable_and_changed_is_explicit() {
    let context = egui::Context::default();
    let mut state = InputState {
      bytes: {
        let mut bytes = [0; 64];
        bytes[..3].copy_from_slice(b"old");
        bytes
      },
      len: 3,
      capacity: 64,
      changed: 9,
      status: AN_STATUS_FAULT
    };
    draw_input(&context, &mut state, egui::RawInput::default());
    draw_input(&context, &mut state, egui::RawInput::default());
    let rect = LAST_WIDGET_RECT.with(|rect| rect.borrow().expect("input response rect"));
    let center = rect.center();
    draw_input(
      &context,
      &mut state,
      egui::RawInput {
        events: vec![
          egui::Event::PointerMoved(center),
          egui::Event::PointerButton {
            pos: center,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::default()
          },
        ],
        ..Default::default()
      }
    );
    draw_input(
      &context,
      &mut state,
      egui::RawInput {
        events: vec![
          egui::Event::PointerMoved(center),
          egui::Event::PointerButton {
            pos: center,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::default()
          },
        ],
        ..Default::default()
      }
    );
    draw_input(
      &context,
      &mut state,
      egui::RawInput {
        events: vec![egui::Event::Text("-edited".to_owned())],
        ..Default::default()
      }
    );
    assert_eq!(state.status, AN_OK);
    assert_eq!(state.changed, 1);
    assert_eq!(&state.bytes[..state.len as usize], b"old-edited");
  }

  #[test]
  fn input_text_rejects_invalid_utf8_without_partial_write() {
    let context = egui::Context::default();
    let mut state = InputState {
      bytes: [0xff; 64],
      len: 1,
      capacity: 8,
      changed: 7,
      status: AN_STATUS_FAULT
    };
    draw_input(&context, &mut state, egui::RawInput::default());
    assert_eq!(state.status, AN_STATUS_INVALID_ARGUMENT);
    assert_eq!(state.bytes[0], 0xff);
    assert_eq!(state.len, 1);
    assert_eq!(state.changed, 7);
  }

  #[test]
  fn input_text_short_buffer_returns_without_partial_write() {
    let context = egui::Context::default();
    let mut state = InputState {
      bytes: {
        let mut bytes = [0; 64];
        bytes[..3].copy_from_slice(b"old");
        bytes
      },
      len: 3,
      capacity: 3,
      changed: 7,
      status: AN_STATUS_FAULT
    };
    draw_input(&context, &mut state, egui::RawInput::default());
    draw_input(&context, &mut state, egui::RawInput::default());
    let rect = LAST_WIDGET_RECT.with(|rect| rect.borrow().expect("input response rect"));
    let center = rect.center();
    draw_input(
      &context,
      &mut state,
      egui::RawInput {
        events: vec![
          egui::Event::PointerMoved(center),
          egui::Event::PointerButton {
            pos: center,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::default()
          },
        ],
        ..Default::default()
      }
    );
    draw_input(
      &context,
      &mut state,
      egui::RawInput {
        events: vec![
          egui::Event::PointerMoved(center),
          egui::Event::PointerButton {
            pos: center,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::default()
          },
        ],
        ..Default::default()
      }
    );
    state.changed = 7;
    draw_input(
      &context,
      &mut state,
      egui::RawInput {
        events: vec![egui::Event::Text("x".to_owned())],
        ..Default::default()
      }
    );
    assert_eq!(state.status, AN_STATUS_BUFFER_TOO_SMALL);
    assert_eq!(&state.bytes[..3], b"old");
    assert_eq!(state.len, 3);
    assert_eq!(state.changed, 7);
  }

  fn draw_ex(
    context: &egui::Context,
    session: u64,
    state: &mut CloseState,
    is_open: &mut u8,
    options: u32,
    input: egui::RawInput
  ) -> AnStatus {
    let mut input = input;
    input.screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0)));
    input.time = Some(1.0);
    let mut status = AN_STATUS_FAULT;
    context.run(input, |ctx| {
      with_callback_scope(session, CallbackKind::Frame, || {
        with_scope(ctx, session, |frame, root| {
          let title = AnStr {
            ptr: b"Closable".as_ptr(),
            len: 8
          };
          status = unsafe {
            (TABLE.panel_ex.unwrap())(
              frame,
              root,
              77,
              title,
              options,
              is_open,
              Some(close_body),
              state as *mut _ as *mut c_void,
              Some(close_callback),
              state as *mut _ as *mut c_void
            )
          };
        })
      });
    });
    status
  }

  fn draw_legacy(context: &egui::Context, session: u64, state: &mut CloseState, input: egui::RawInput) -> AnStatus {
    let mut input = input;
    input.screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0)));
    input.time = Some(1.0);
    let mut status = AN_STATUS_FAULT;
    context.run(input, |ctx| {
      with_callback_scope(session, CallbackKind::Frame, || {
        with_scope(ctx, session, |frame, root| {
          let title = AnStr {
            ptr: b"Legacy".as_ptr(),
            len: 6
          };
          status =
            unsafe { (TABLE.panel.unwrap())(frame, root, 78, title, Some(close_body), state as *mut _ as *mut c_void) };
        })
      });
    });
    status
  }

  #[test]
  fn real_window_close_pointer_transition_notifies_once_and_reopens() {
    let context = egui::Context::default();
    let mut state = CloseState::default();
    let mut open = 1;
    assert_eq!(
      draw_ex(&context, 90, &mut state, &mut open, 0, egui::RawInput::default()),
      AN_OK
    );
    assert_eq!(state.body_calls, 1);
    let rect = test_support::last_window_rect().expect("window response rect");
    let close = egui::pos2(rect.right() - 13.0, rect.top() + 13.0);
    let pointer = |pressed| egui::RawInput {
      events: vec![
        egui::Event::PointerMoved(close),
        egui::Event::PointerButton {
          pos: close,
          button: egui::PointerButton::Primary,
          pressed,
          modifiers: egui::Modifiers::default()
        },
      ],
      ..Default::default()
    };
    let _ = draw_ex(
      &context,
      90,
      &mut state,
      &mut open,
      0,
      egui::RawInput {
        events: vec![egui::Event::PointerMoved(close)],
        ..Default::default()
      }
    );
    assert_eq!(draw_ex(&context, 90, &mut state, &mut open, 0, pointer(true)), AN_OK);
    assert_eq!(draw_ex(&context, 90, &mut state, &mut open, 0, pointer(false)), AN_OK);
    assert_eq!(open, 0);
    assert_eq!(state.close_calls, 1);
    assert_eq!(
      state.callback_panel_status, AN_OK,
      "close callback must receive restored parent scope"
    );
    assert_eq!(state.body_calls, 4);

    assert_eq!(
      draw_ex(&context, 90, &mut state, &mut open, 0, egui::RawInput::default()),
      AN_OK
    );
    assert_eq!(state.body_calls, 4, "hidden windows do not invoke the body");
    open = 1;
    assert_eq!(
      draw_ex(&context, 90, &mut state, &mut open, 0, egui::RawInput::default()),
      AN_OK
    );
    assert_eq!(state.body_calls, 5);
    state.callback_status = AN_STATUS_FAULT;
    let rect = test_support::last_window_rect().expect("reopened window response rect");
    let close = egui::pos2(rect.right() - 13.0, rect.top() + 13.0);
    assert_eq!(
      draw_ex(
        &context,
        90,
        &mut state,
        &mut open,
        0,
        egui::RawInput {
          events: vec![egui::Event::PointerMoved(close)],
          ..Default::default()
        }
      ),
      AN_OK
    );
    assert_eq!(
      draw_ex(
        &context,
        90,
        &mut state,
        &mut open,
        0,
        egui::RawInput {
          events: vec![
            egui::Event::PointerMoved(close),
            egui::Event::PointerButton {
              pos: close,
              button: egui::PointerButton::Primary,
              pressed: true,
              modifiers: egui::Modifiers::default()
            }
          ],
          ..Default::default()
        }
      ),
      AN_OK
    );
    assert_eq!(
      draw_ex(
        &context,
        90,
        &mut state,
        &mut open,
        0,
        egui::RawInput {
          events: vec![
            egui::Event::PointerMoved(close),
            egui::Event::PointerButton {
              pos: close,
              button: egui::PointerButton::Primary,
              pressed: false,
              modifiers: egui::Modifiers::default()
            }
          ],
          ..Default::default()
        }
      ),
      AN_STATUS_FAULT
    );
    assert_eq!(open, 0);
    assert_eq!(state.close_calls, 2);
  }

  #[test]
  fn close_and_title_bar_options_are_independent() {
    let context = egui::Context::default();
    let mut state = CloseState::default();
    let mut open = 1;
    assert_eq!(
      draw_ex(
        &context,
        91,
        &mut state,
        &mut open,
        AN_UI_WINDOW_NO_CLOSE_BUTTON,
        egui::RawInput::default()
      ),
      AN_OK
    );
    let rect = test_support::last_window_rect().expect("no-close window response rect");
    let close = egui::pos2(rect.right() - 13.0, rect.top() + 13.0);
    assert_eq!(
      draw_ex(
        &context,
        91,
        &mut state,
        &mut open,
        AN_UI_WINDOW_NO_CLOSE_BUTTON,
        egui::RawInput {
          events: vec![
            egui::Event::PointerMoved(close),
            egui::Event::PointerButton {
              pos: close,
              button: egui::PointerButton::Primary,
              pressed: true,
              modifiers: egui::Modifiers::default()
            },
            egui::Event::PointerButton {
              pos: close,
              button: egui::PointerButton::Primary,
              pressed: false,
              modifiers: egui::Modifiers::default()
            }
          ],
          ..Default::default()
        }
      ),
      AN_OK
    );
    assert_eq!(open, 1);
    assert_eq!(state.close_calls, 0);

    let mut no_title_open = 1;
    assert_eq!(
      draw_ex(
        &context,
        92,
        &mut state,
        &mut no_title_open,
        AN_UI_WINDOW_NO_TITLE_BAR,
        egui::RawInput::default()
      ),
      AN_OK
    );
    assert_eq!(no_title_open, 1);
    assert_eq!(state.close_calls, 0);
  }
}
