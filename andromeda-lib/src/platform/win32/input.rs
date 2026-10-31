//! Win32 message production and Present-thread RawInput consumption.

use egui::{Event, Pos2, RawInput};
use std::time::Instant;
use windows::Win32::{
  Foundation::{HWND, POINT, RECT},
  System::LibraryLoader::{GetModuleHandleA, GetProcAddress},
  UI::WindowsAndMessaging::GetClientRect
};
use windows_core::PCSTR;

use super::state::{InputEvent, Queue, VK_C, VK_V, VK_X};
use super::{capture, clipboard, ime, shortcut, state};

pub(super) fn map_vk(vk: u32) -> Option<egui::Key> {
  Some(match vk {
    0x08 => egui::Key::Backspace,
    0x09 => egui::Key::Tab,
    0x0D => egui::Key::Enter,
    0x1B => egui::Key::Escape,
    0x20 => egui::Key::Space,
    0x25 => egui::Key::ArrowLeft,
    0x26 => egui::Key::ArrowUp,
    0x27 => egui::Key::ArrowRight,
    0x28 => egui::Key::ArrowDown,
    _ => return None
  })
}

pub(super) fn unpack_message_point(lparam: isize) -> Pos2 {
  Pos2::new((lparam as i16) as f32, ((lparam >> 16) as i16) as f32)
}

pub(super) fn client_point_from_screen(screen: POINT, client_origin: POINT) -> Pos2 {
  Pos2::new((screen.x - client_origin.x) as f32, (screen.y - client_origin.y) as f32)
}

pub(super) unsafe fn wheel_client_point(hwnd: HWND, lparam: isize) -> Option<Pos2> {
  if hwnd.0.is_null() {
    return None;
  }
  let mut point = POINT {
    x: (lparam as i16) as i32,
    y: ((lparam >> 16) as i16) as i32
  };
  let module = GetModuleHandleA(PCSTR(b"user32.dll\0".as_ptr())).ok()?;
  let address = GetProcAddress(module, PCSTR(b"ScreenToClient\0".as_ptr()))?;
  let screen_to_client: unsafe extern "system" fn(HWND, *mut POINT) -> i32 = std::mem::transmute(address);
  if screen_to_client(hwnd, &mut point) == 0 {
    return None;
  }
  Some(Pos2::new(point.x as f32, point.y as f32))
}

pub(super) fn enqueue_event_locked(q: &mut Queue, event: InputEvent) {
  if q.events.len() == state::CAPACITY {
    q.reset_keys = q.pressed.clone();
    q.reset_buttons = q.pressed_buttons.clone();
    q.events.clear();
    q.reset = true;
  }
  q.events.push_back(event);
}

pub(crate) fn record_message(hwnd: HWND, message: u32, wparam: usize, lparam: isize) -> bool {
  if message == state::WM_NCDESTROY {
    super::cursor::withdraw_claim();
    super::cursor::clear_eligibility();
    return false;
  }
  if message == state::WM_KILLFOCUS {
    super::cursor::withdraw_claim();
    super::cursor::clear_eligibility();
  }
  let key_message = matches!(
    message,
    state::WM_KEYDOWN | state::WM_KEYUP | state::WM_SYSKEYDOWN | state::WM_SYSKEYUP
  );
  let lifecycle = matches!(message, state::WM_SETFOCUS | state::WM_KILLFOCUS | state::WM_DPICHANGED);
  let mut snapshot = capture::current_interactive_snapshot(hwnd);
  let os_keyboard_capture = snapshot.as_ref().is_some_and(|snapshot| snapshot.wants_keyboard);
  let os_generation = state::queue().lock().ok().map(|q| q.generation);
  let paste_text = if os_keyboard_capture &&
    message == state::WM_KEYDOWN &&
    wparam as u32 == VK_V &&
    state::queue().lock().ok().is_some_and(|q| q.modifiers.ctrl)
  {
    unsafe { clipboard::clipboard_read() }
  } else {
    None
  };
  let ime_events = if os_keyboard_capture && message == state::WM_IME_COMPOSITION {
    unsafe { ime::ime_composition(hwnd, lparam) }
  } else {
    Vec::new()
  };
  let mut consumed = false;
  if let Ok(mut q) = state::queue().lock() {
    if os_generation.is_some_and(|generation| generation != 0 && generation != q.generation) {
      drop(q);
      capture::refresh_cursor_eligibility(hwnd);
      return false;
    }
    if snapshot
      .as_ref()
      .is_some_and(|snapshot| snapshot.generation != 0 && snapshot.generation != q.generation)
    {
      snapshot = None;
    }
    if q.target != 0 && q.target != hwnd.0 as isize {
      drop(q);
      capture::refresh_cursor_eligibility(hwnd);
      return false;
    }
    if q.target == 0 {
      q.target = hwnd.0 as isize;
    }
    if message == state::WM_DPICHANGED {
      capture::clear_interactive_snapshot(hwnd);
      snapshot = None;
    }
    if let Some(point) = match message {
      state::WM_MOUSEMOVE |
      state::WM_LBUTTONDOWN |
      state::WM_LBUTTONUP |
      state::WM_RBUTTONDOWN |
      state::WM_RBUTTONUP => Some(unpack_message_point(lparam)),
      state::WM_MOUSEWHEEL => unsafe { wheel_client_point(hwnd, lparam) },
      _ => None
    } {
      q.last_pos = point;
    }
    let keyboard_capture = snapshot.as_ref().is_some_and(|snapshot| snapshot.wants_keyboard);
    let pointer_inside = snapshot.as_ref().is_some_and(|snapshot| {
      snapshot
        .regions
        .iter()
        .any(|rect| capture::native_rect_contains(*rect, q.last_pos))
    });
    let ui_key_release =
      matches!(message, state::WM_KEYUP | state::WM_SYSKEYUP) && q.pressed.contains(&(wparam as u32));
    let pointer_capture = pointer_inside || !q.pressed_buttons.is_empty();
    capture::sync_capture_locked(&mut q, keyboard_capture || pointer_capture || ui_key_release);
    if key_message {
      let key = wparam as u32;
      if matches!(key, 0x10 | 0x11 | 0x12 | 0x5B | 0x5C) {
        update_modifier(
          &mut q.modifiers,
          key,
          message == state::WM_KEYDOWN || message == state::WM_SYSKEYDOWN
        );
      }
    }
    if matches!(
      shortcut::handle(&mut q, message, wparam, lparam),
      shortcut::ShortcutResult::Consume
    ) {
      capture::sync_capture_locked(&mut q, keyboard_capture || pointer_capture || ui_key_release);
      drop(q);
      capture::refresh_cursor_eligibility(hwnd);
      return true;
    }
    if matches!(message, state::WM_KEYUP | state::WM_SYSKEYUP) {
      let key = wparam as u32;
      if q.suppressed_keys.iter().any(|held| *held == key) {
        q.suppressed_keys.retain(|held| *held != key);
        drop(q);
        capture::refresh_cursor_eligibility(hwnd);
        return true;
      }
      if q.game_pressed.iter().any(|held| *held == key) {
        q.game_pressed.retain(|held| *held != key);
        drop(q);
        capture::refresh_cursor_eligibility(hwnd);
        return false;
      }
    }
    if !keyboard_capture && matches!(message, state::WM_KEYDOWN | state::WM_SYSKEYDOWN) {
      let key = wparam as u32;
      if q.suppressed_keys.contains(&key) {
        drop(q);
        capture::refresh_cursor_eligibility(hwnd);
        return true;
      }
      if !q.game_pressed.contains(&key) {
        q.game_pressed.push(key);
      }
      drop(q);
      capture::refresh_cursor_eligibility(hwnd);
      return false;
    }
    if keyboard_capture &&
      matches!(message, state::WM_KEYDOWN | state::WM_SYSKEYDOWN) &&
      q.game_pressed.contains(&(wparam as u32))
    {
      drop(q);
      capture::refresh_cursor_eligibility(hwnd);
      return false;
    }
    let mouse_button = match message {
      state::WM_LBUTTONDOWN | state::WM_LBUTTONUP => Some(egui::PointerButton::Primary),
      state::WM_RBUTTONDOWN | state::WM_RBUTTONUP => Some(egui::PointerButton::Secondary),
      _ => None
    };
    if let Some(button) = mouse_button {
      let down = matches!(message, state::WM_LBUTTONDOWN | state::WM_RBUTTONDOWN);
      if !down && q.suppressed_buttons.contains(&button) {
        q.suppressed_buttons.retain(|held| *held != button);
        drop(q);
        capture::refresh_cursor_eligibility(hwnd);
        return true;
      }
      if !down && q.game_buttons.contains(&button) {
        q.game_buttons.retain(|held| *held != button);
        let last_pos = q.last_pos;
        enqueue_event_locked(&mut q, state::InputEvent::Button(button, false, last_pos.x, last_pos.y));
        drop(q);
        capture::refresh_cursor_eligibility(hwnd);
        return false;
      }
      if !pointer_inside && down && !q.pressed_buttons.contains(&button) {
        if q.suppressed_buttons.contains(&button) {
          drop(q);
          capture::refresh_cursor_eligibility(hwnd);
          return true;
        }
        if !q.game_buttons.contains(&button) {
          q.game_buttons.push(button);
        }
        let last_pos = q.last_pos;
        enqueue_event_locked(&mut q, state::InputEvent::Button(button, true, last_pos.x, last_pos.y));
        drop(q);
        capture::refresh_cursor_eligibility(hwnd);
        return false;
      }
      if pointer_inside && down && q.game_buttons.contains(&button) {
        drop(q);
        capture::refresh_cursor_eligibility(hwnd);
        return false;
      }
    }
    let event = if lifecycle ||
      message == state::WM_MOUSEMOVE ||
      (matches!(
        message,
        state::WM_LBUTTONDOWN | state::WM_LBUTTONUP | state::WM_RBUTTONDOWN | state::WM_RBUTTONUP
      ) && pointer_capture) ||
      (message == state::WM_MOUSEWHEEL && pointer_inside) ||
      (key_message && (keyboard_capture || ui_key_release)) ||
      (matches!(
        message,
        state::WM_CHAR | state::WM_IME_STARTCOMPOSITION | state::WM_IME_ENDCOMPOSITION | state::WM_IME_COMPOSITION
      ) && (keyboard_capture || !q.pressed.is_empty()))
    {
      match message {
        state::WM_MOUSEMOVE => Some(state::InputEvent::Move(
          (lparam as i16) as f32,
          ((lparam >> 16) as i16) as f32
        )),
        state::WM_LBUTTONDOWN => Some(state::InputEvent::Button(
          egui::PointerButton::Primary,
          true,
          q.last_pos.x,
          q.last_pos.y
        )),
        state::WM_LBUTTONUP => Some(state::InputEvent::Button(
          egui::PointerButton::Primary,
          false,
          q.last_pos.x,
          q.last_pos.y
        )),
        state::WM_RBUTTONDOWN => Some(state::InputEvent::Button(
          egui::PointerButton::Secondary,
          true,
          q.last_pos.x,
          q.last_pos.y
        )),
        state::WM_RBUTTONUP => Some(state::InputEvent::Button(
          egui::PointerButton::Secondary,
          false,
          q.last_pos.x,
          q.last_pos.y
        )),
        state::WM_MOUSEWHEEL => Some(state::InputEvent::Wheel((((wparam >> 16) as i16) as f32) / 120.0)),
        state::WM_KEYDOWN => {
          let key = wparam as u32;
          if q.modifiers.ctrl {
            match key {
              VK_C => Some(state::InputEvent::Copy),
              VK_X => Some(state::InputEvent::Cut),
              VK_V => paste_text.map(state::InputEvent::Paste),
              _ => None
            }
          } else {
            if !q.pressed.contains(&key) {
              q.pressed.push(key);
            }
            update_modifier(&mut q.modifiers, key, true);
            Some(state::InputEvent::Key(true, key))
          }
        }
        state::WM_KEYUP | state::WM_SYSKEYUP => {
          let key = wparam as u32;
          q.pressed.retain(|pressed| *pressed != key);
          update_modifier(&mut q.modifiers, key, false);
          Some(state::InputEvent::Key(false, key))
        }
        state::WM_CHAR => {
          let unit = wparam as u16;
          if unit < 0x20 && unit != 0x09 {
            q.pending_high_surrogate = None;
            let consume = keyboard_capture || !q.pressed.is_empty();
            drop(q);
            capture::refresh_cursor_eligibility(hwnd);
            return consume;
          }
          if (0xD800..=0xDBFF).contains(&unit) {
            q.pending_high_surrogate = Some(unit);
            None
          } else if (0xDC00..=0xDFFF).contains(&unit) {
            q.pending_high_surrogate
              .take()
              .and_then(|high| char::from_u32(0x10000 + (((high as u32) - 0xD800) << 10) + (unit as u32 - 0xDC00)))
              .map(|text| state::InputEvent::Text(text.to_string()))
          } else {
            q.pending_high_surrogate = None;
            char::from_u32(unit as u32).map(|text| state::InputEvent::Text(text.to_string()))
          }
        }
        state::WM_IME_STARTCOMPOSITION => Some(state::InputEvent::Ime(vec![egui::ImeEvent::Enabled])),
        state::WM_IME_ENDCOMPOSITION => Some(state::InputEvent::Ime(vec![egui::ImeEvent::Disabled])),
        state::WM_IME_COMPOSITION => Some(state::InputEvent::Ime(ime_events)),
        state::WM_SYSKEYDOWN => {
          let key = wparam as u32;
          if !q.pressed.contains(&key) {
            q.pressed.push(key);
          }
          update_modifier(&mut q.modifiers, key, true);
          Some(state::InputEvent::Key(true, key))
        }
        state::WM_SETFOCUS => {
          q.focused = true;
          Some(state::InputEvent::Focus(true))
        }
        state::WM_KILLFOCUS => {
          let releases = q
            .pressed
            .drain(..)
            .map(|key| state::InputEvent::Key(false, key))
            .collect::<Vec<_>>();
          for release in releases {
            if q.events.len() == state::CAPACITY {
              q.events.pop_front();
              q.reset = true;
            }
            q.events.push_back(release);
          }
          let buttons = q.pressed_buttons.drain(..).collect::<Vec<_>>();
          let last_pos = q.last_pos;
          for button in buttons {
            if q.events.len() == state::CAPACITY {
              q.events.pop_front();
              q.reset = true;
            }
            q.events
              .push_back(state::InputEvent::Button(button, false, last_pos.x, last_pos.y));
          }
          q.modifiers = egui::Modifiers::default();
          q.focused = false;
          q.shortcut_pressed = false;
          q.shortcut_key = None;
          q.game_pressed.clear();
          q.game_buttons.clear();
          q.suppressed_keys.clear();
          q.suppressed_buttons.clear();
          Some(state::InputEvent::Focus(false))
        }
        state::WM_DPICHANGED => Some(state::InputEvent::Reset),
        _ => None
      }
    } else {
      None
    };
    if let Some(event) = event {
      if let state::InputEvent::Move(x, y) = event.clone() {
        q.last_pos = Pos2::new(x, y);
      }
      if let state::InputEvent::Button(button, pressed, _, _) = event.clone() {
        if pressed {
          if !q.pressed_buttons.contains(&button) {
            q.pressed_buttons.push(button);
          }
        } else {
          q.pressed_buttons.retain(|held| *held != button);
        }
      }
      enqueue_event_locked(&mut q, event);
    }
    consumed = match message {
      state::WM_LBUTTONDOWN | state::WM_LBUTTONUP | state::WM_RBUTTONDOWN | state::WM_RBUTTONUP => pointer_capture,
      state::WM_MOUSEWHEEL => pointer_inside,
      state::WM_KEYDOWN | state::WM_KEYUP | state::WM_SYSKEYDOWN | state::WM_SYSKEYUP => {
        keyboard_capture || ui_key_release
      }
      state::WM_CHAR | state::WM_IME_STARTCOMPOSITION | state::WM_IME_ENDCOMPOSITION | state::WM_IME_COMPOSITION => {
        keyboard_capture || !q.pressed.is_empty()
      }
      _ => false
    };
  }
  capture::refresh_cursor_eligibility(hwnd);
  consumed
}

/// Seed focus state from the HWND thread after subclass installation.
///
/// A window that was already focused before Andromeda attaches does not emit a
/// second `WM_SETFOCUS`. `install_wndproc` runs on the owned HWND thread, so
/// `GetFocus` is the correct native query here; querying it from Present would
/// observe the wrong thread's focus state.
pub(super) unsafe fn seed_focus(hwnd: HWND) {
  let focused = GetModuleHandleA(PCSTR(b"user32.dll\0".as_ptr()))
    .ok()
    .and_then(|module| GetProcAddress(module, PCSTR(b"GetFocus\0".as_ptr())))
    .map(|address| {
      let get_focus: unsafe extern "system" fn() -> HWND = std::mem::transmute(address);
      get_focus() == hwnd
    })
    .unwrap_or(false);
  if let Ok(mut q) = state::queue().lock() {
    if q.target == 0 || q.target == hwnd.0 as isize {
      q.focused = focused;
    }
  }
}

pub(crate) fn take_input(hwnd: HWND) -> RawInput {
  let mut input = RawInput::default();
  let Ok(mut q) = state::queue().lock() else { return input };
  if q.target != hwnd.0 as isize {
    return input;
  }
  if q.reset {
    input.events.push(Event::PointerGone);
    for key in q.reset_keys.drain(..) {
      if let Some(key) = map_vk(key) {
        input.events.push(Event::Key {
          key,
          physical_key: None,
          pressed: false,
          repeat: false,
          modifiers: egui::Modifiers::default()
        });
      }
    }
    let last_pos = q.last_pos;
    for button in q.reset_buttons.drain(..) {
      input.events.push(Event::PointerButton {
        pos: last_pos,
        button,
        pressed: false,
        modifiers: egui::Modifiers::default()
      });
    }
    q.modifiers = egui::Modifiers::default();
    q.pending_high_surrogate = None;
    q.pressed.clear();
    q.pressed_buttons.clear();
    q.reset = false;
  }
  input.focused = q.focused;
  input.modifiers = q.modifiers;
  while let Some(event) = q.events.pop_front() {
    match event {
      state::InputEvent::Move(x, y) => input.events.push(Event::PointerMoved(Pos2::new(x, y))),
      state::InputEvent::Button(button, down, x, y) => input.events.push(Event::PointerButton {
        pos: Pos2::new(x, y),
        button,
        pressed: down,
        modifiers: input.modifiers
      }),
      state::InputEvent::Text(text) => input.events.push(Event::Text(text)),
      state::InputEvent::Copy => input.events.push(Event::Copy),
      state::InputEvent::Cut => input.events.push(Event::Cut),
      state::InputEvent::Paste(text) => input.events.push(Event::Paste(text)),
      state::InputEvent::Ime(events) => input.events.extend(events.into_iter().map(Event::Ime)),
      state::InputEvent::Focus(focused) => input.focused = focused,
      state::InputEvent::Wheel(y) => input.events.push(Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: egui::vec2(0.0, y),
        modifiers: input.modifiers
      }),
      state::InputEvent::Reset => input.events.push(Event::PointerGone),
      // VK-to-egui mapping is intentionally left to the platform integration lane;
      // retaining the event here still makes overflow/reset and ordering testable.
      state::InputEvent::Key(pressed, vk) => {
        if let Some(key) = map_vk(vk) {
          input.events.push(Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: input.modifiers
          });
        }
      }
    }
  }
  if let Ok(rect) = RectFor::new(hwnd) {
    input.screen_rect = Some(egui::Rect::from_min_size(
      Pos2::ZERO,
      egui::vec2(rect.width / rect.scale, rect.height / rect.scale)
    ));
  }
  input.time = Some(state::START.get_or_init(Instant::now).elapsed().as_secs_f64());
  input
}

pub(super) fn update_modifier(modifiers: &mut egui::Modifiers, vk: u32, down: bool) {
  match vk {
    0x10 => modifiers.shift = down,
    0x11 => modifiers.ctrl = down,
    0x12 => modifiers.alt = down,
    0x5B | 0x5C => modifiers.mac_cmd = down,
    _ => {}
  }
  modifiers.command = modifiers.ctrl || modifiers.mac_cmd;
}

struct RectFor {
  width: f32,
  height: f32,
  scale: f32
}
impl RectFor {
  fn new(hwnd: HWND) -> Result<Self, ()> {
    let mut r = RECT::default();
    unsafe {
      GetClientRect(hwnd, &mut r).map_err(|_| ())?;
    }
    Ok(Self {
      width: (r.right - r.left) as f32,
      height: (r.bottom - r.top) as f32,
      scale: super::window::pixels_per_point(hwnd)
    })
  }
}
