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
  AN_OK, AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_STALE, AnHeader, AnStatus, AnStr, AnUiScopeFn, AnUiV1
};

const MAX_STRING: u64 = 64 * 1024;
const MAX_DEPTH: u32 = 32;
static NEXT_TOKEN: AtomicU64 = AtomicU64::new(1);

#[cfg(test)]
thread_local! {
  static LAST_WIDGET_RECT: RefCell<Option<egui::Rect>> = const { RefCell::new(None) };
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
    minor: 0
  },
  panel: Some(panel),
  label: Some(label),
  button: Some(button),
  checkbox: Some(checkbox),
  slider_f32: Some(slider_f32)
};

#[cfg(test)]
pub(crate) mod test_support {
  use super::{AnStr, AnUiScopeFn, TABLE, with_scope};
  use crate::egui_backend::win32_backend;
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
      with_scope(context, 44, |frame, root| {
        let title = AnStr {
          ptr: b"Panel".as_ptr(),
          len: 5
        };
        assert_eq!(
          unsafe { (TABLE.panel.unwrap())(frame, root, 1, title, Some(callback), state) },
          super::AN_OK
        );
      });
    });
    let frame_input = input::finish_frame(context);
    let (hwnd, generation) = win32_backend::bind_test_target();
    win32_backend::publish_interactive_snapshot(
      hwnd,
      generation,
      1.0,
      &frame_input.regions,
      frame_input.wants_keyboard
    );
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
    let (hwnd, generation) = win32_backend::bind_test_target();
    win32_backend::publish_interactive_snapshot(
      hwnd,
      generation,
      1.0,
      &frame_input.regions,
      frame_input.wants_keyboard
    );
    text_rect
  }

  pub(crate) fn last_widget_rect() -> Option<egui::Rect> {
    super::LAST_WIDGET_RECT.with(|rect| *rect.borrow())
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
      if let Some(parent) = self.parent {
        if let Some((_, entry)) = registry
          .entries
          .iter_mut()
          .find(|(token, entry)| *token == parent && entry.frame == self.frame)
        {
          entry.active = true;
        }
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

unsafe fn panel_impl(
  frame: u64,
  scope: u64,
  raw_id: u64,
  raw_title: AnStr,
  body: Option<AnUiScopeFn>,
  user: *mut c_void
) -> AnStatus {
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
  let result = catch_unwind(AssertUnwindSafe(|| {
    let mut status = AN_OK;
    let window_response = egui::Window::new(title).id(id).show(context, |ui| {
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
    }
    status
  }))
  .unwrap_or(AN_STATUS_FAULT);
  drop(guard);
  result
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

#[cfg(test)]
mod tests {
  use super::*;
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

  fn draw_panel(context: &egui::Context, callback: AnUiScopeFn, state: &mut ClickState, input: egui::RawInput) {
    let mut input = input;
    input.screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0)));
    input.time = Some(1.0);
    context.run(input, |ctx| {
      with_scope(ctx, 44, |frame, root| {
        let title = AnStr {
          ptr: b"Panel".as_ptr(),
          len: 5
        };
        assert_eq!(
          unsafe { (TABLE.panel.unwrap())(frame, root, 1, title, Some(callback), state as *mut _ as *mut c_void) },
          AN_OK
        );
      });
    });
  }

  #[test]
  fn root_rejects_widgets_but_nested_scope_is_stale_after_frame() {
    let context = egui::Context::default();
    let mut saved = (0, 0);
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
    });
  }

  #[test]
  fn real_egui_pass_paints_and_runs_nested_widget_callbacks() {
    let context = egui::Context::default();
    context.begin_pass(egui::RawInput::default());
    let mut panel_status = AN_STATUS_FAULT;
    let mut frame_token = 0;
    let mut stale_state = StaleState::default();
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
}
