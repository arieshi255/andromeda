use std::collections::VecDeque;
use std::{
  sync::{
    Mutex, OnceLock,
    atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering}
  },
  time::Instant
};

use egui::{Event, Pos2, RawInput};
use windows::Win32::System::DataExchange::{
  CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData
};
use windows::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::{
  Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
  System::Ole::CF_UNICODETEXT,
  UI::Input::Ime::{
    CANDIDATEFORM, CFS_CANDIDATEPOS, CFS_POINT, COMPOSITIONFORM, GCS_COMPSTR, GCS_RESULTSTR, ImmGetCompositionStringW,
    ImmGetContext, ImmReleaseContext, ImmSetCandidateWindow, ImmSetCompositionWindow
  },
  UI::WindowsAndMessaging::{
    CallNextHookEx, CallWindowProcW, GWLP_WNDPROC, GetClientRect, GetWindowLongPtrW, GetWindowThreadProcessId, HHOOK,
    IDC_ARROW, IDC_HAND, IDC_IBEAM, LoadCursorW, PM_REMOVE, PostMessageW, SetCursor, SetWindowLongPtrW,
    SetWindowsHookExW, UnhookWindowsHookEx, WH_GETMESSAGE, WNDPROC
  }
};
use windows_core::PCSTR;

const CAPACITY: usize = 512;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_KEYDOWN: u32 = 0x0100;
const WM_KEYUP: u32 = 0x0101;
const WM_SYSKEYDOWN: u32 = 0x0104;
const WM_SYSKEYUP: u32 = 0x0105;
const WM_CHAR: u32 = 0x0102;
const WM_SETFOCUS: u32 = 0x0007;
const WM_KILLFOCUS: u32 = 0x0008;
const WM_RBUTTONDOWN: u32 = 0x0204;
const WM_RBUTTONUP: u32 = 0x0205;
const WM_MOUSEWHEEL: u32 = 0x020A;
const WM_DPICHANGED: u32 = 0x02E0;
const WM_ANDROMEDA_BIND: u32 = 0x8000 + 0x3A;
const VK_C: u32 = 0x43;
const VK_V: u32 = 0x56;
const VK_X: u32 = 0x58;
const WM_IME_STARTCOMPOSITION: u32 = 0x010D;
const WM_IME_ENDCOMPOSITION: u32 = 0x010E;
const WM_IME_COMPOSITION: u32 = 0x010F;
const WM_NCDESTROY: u32 = 0x0082;

#[derive(Clone)]
enum InputEvent {
  Move(f32, f32),
  Button(egui::PointerButton, bool, f32, f32),
  Key(bool, u32),
  Text(String),
  Copy,
  Cut,
  Paste(String),
  Ime(Vec<egui::ImeEvent>),
  Focus(bool),
  Wheel(f32),
  Reset
}

fn map_vk(vk: u32) -> Option<egui::Key> {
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

struct Queue {
  target: isize,
  generation: u64,
  last_pos: Pos2,
  pressed: Vec<u32>,
  pressed_buttons: Vec<egui::PointerButton>,
  game_pressed: Vec<u32>,
  game_buttons: Vec<egui::PointerButton>,
  suppressed_keys: Vec<u32>,
  suppressed_buttons: Vec<egui::PointerButton>,
  reset_keys: Vec<u32>,
  reset_buttons: Vec<egui::PointerButton>,
  modifiers: egui::Modifiers,
  pending_high_surrogate: Option<u16>,
  focused: bool,
  shortcut_pressed: bool,
  shortcut_key: Option<u32>,
  events: VecDeque<InputEvent>,
  reset: bool
}
static QUEUE: OnceLock<Mutex<Queue>> = OnceLock::new();
static WNDPROC_ORIGINAL: OnceLock<Mutex<std::collections::HashMap<isize, WNDPROC>>> = OnceLock::new();
struct PlatformEnvelope {
  hwnd: isize,
  generation: u64,
  output: egui::PlatformOutput
}
static PLATFORM_QUEUE: OnceLock<Mutex<VecDeque<PlatformEnvelope>>> = OnceLock::new();
static CAPTURE: AtomicBool = AtomicBool::new(false);
static START: OnceLock<Instant> = OnceLock::new();
static PENDING_HOOK: AtomicIsize = AtomicIsize::new(0);
static BOUND_HWND: AtomicIsize = AtomicIsize::new(0);
static WINDOW_GENERATION: AtomicU64 = AtomicU64::new(1);
const WM_ANDROMEDA_OUTPUT: u32 = WM_ANDROMEDA_BIND + 1;

#[cfg(test)]
static INSTALL_ACK: OnceLock<Mutex<Option<std::sync::mpsc::Sender<()>>>> = OnceLock::new();

fn queue() -> &'static Mutex<Queue> {
  QUEUE.get_or_init(|| {
    Mutex::new(Queue {
      target: 0,
      generation: 0,
      last_pos: Pos2::ZERO,
      pressed: Vec::new(),
      pressed_buttons: Vec::new(),
      game_pressed: Vec::new(),
      game_buttons: Vec::new(),
      suppressed_keys: Vec::new(),
      suppressed_buttons: Vec::new(),
      reset_keys: Vec::new(),
      reset_buttons: Vec::new(),
      modifiers: egui::Modifiers::default(),
      pending_high_surrogate: None,
      focused: false,
      shortcut_pressed: false,
      shortcut_key: None,
      events: VecDeque::with_capacity(CAPACITY),
      reset: false
    })
  })
}

fn wndproc_originals() -> &'static Mutex<std::collections::HashMap<isize, WNDPROC>> {
  WNDPROC_ORIGINAL.get_or_init(|| Mutex::new(std::collections::HashMap::new()))
}

/// Must be called on the selected window's thread. The previous procedure is
/// retained and is always called by `wndproc_hook`.
pub(crate) unsafe fn install_wndproc(hwnd: HWND) -> bool {
  if let Ok(originals) = wndproc_originals().lock() {
    if originals.contains_key(&(hwnd.0 as isize)) {
      return true;
    }
  }
  let previous = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, wndproc_hook as usize as isize);
  if previous == 0 {
    return false;
  }
  if let Ok(mut originals) = wndproc_originals().lock() {
    originals.insert(hwnd.0 as isize, Some(std::mem::transmute(previous)));
  } else {
    let _ = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, previous);
    return false;
  }
  BOUND_HWND.store(hwnd.0 as isize, Ordering::Release);
  #[cfg(test)]
  if let Ok(mut sender) = INSTALL_ACK.get_or_init(|| Mutex::new(None)).lock() {
    if let Some(sender) = sender.take() {
      let _ = sender.send(());
    }
  }
  true
}

/// Present requests this without waiting. The thread hook performs subclassing on
/// the HWND thread when the private message is dispatched.
pub(crate) unsafe fn request_wndproc_install(hwnd: HWND) {
  if BOUND_HWND.load(Ordering::Acquire) == hwnd.0 as isize || PENDING_HOOK.load(Ordering::Acquire) != 0 {
    return;
  }
  let thread = GetWindowThreadProcessId(hwnd, None);
  if thread == 0 {
    return;
  }
  if let Ok(hook) = SetWindowsHookExW(WH_GETMESSAGE, Some(bind_hook), None, thread) {
    PENDING_HOOK.store(hook.0 as isize, Ordering::Release);
    let _ = PostMessageW(Some(hwnd), WM_ANDROMEDA_BIND, WPARAM(0), LPARAM(0));
  } else {
    log::warn!(
      "failed to install HWND-thread WH_GETMESSAGE hook: {:?}",
      windows::Win32::Foundation::GetLastError()
    );
  }
}

unsafe extern "system" fn bind_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
  if code >= 0 && wparam.0 as u32 == PM_REMOVE.0 && lparam.0 >= 0 {
    let message = &*(lparam.0 as *const windows::Win32::UI::WindowsAndMessaging::MSG);
    if message.message == WM_ANDROMEDA_BIND {
      let _ = install_wndproc(message.hwnd);
      let hook = PENDING_HOOK.swap(0, Ordering::AcqRel);
      if hook != 0 {
        let _ = UnhookWindowsHookEx(HHOOK(hook as _));
      }
    }
  }
  CallNextHookEx(None, code, wparam, lparam)
}

unsafe fn teardown_window(hwnd: HWND) -> WNDPROC {
  let key = hwnd.0 as isize;
  let previous = wndproc_originals().lock().ok()?.get(&key).copied().flatten();
  let head = GetWindowLongPtrW(hwnd, GWLP_WNDPROC);
  if head == wndproc_hook as usize as isize {
    if let Some(previous) = previous {
      let _ = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, previous as usize as isize);
    }
  }
  if let Ok(mut originals) = wndproc_originals().lock() {
    originals.remove(&key);
  }
  if BOUND_HWND
    .compare_exchange(key, 0, Ordering::AcqRel, Ordering::Acquire)
    .is_ok()
  {
    crate::internal::swapchain_util::retire_window(key as usize);
    WINDOW_GENERATION.fetch_add(1, Ordering::AcqRel);
    if let Ok(mut q) = queue().lock() {
      q.target = 0;
      q.generation = 0;
      q.events.clear();
      q.pressed.clear();
      q.pressed_buttons.clear();
      q.game_pressed.clear();
      q.game_buttons.clear();
      q.suppressed_keys.clear();
      q.suppressed_buttons.clear();
      q.reset_keys.clear();
      q.reset_buttons.clear();
      q.modifiers = egui::Modifiers::default();
      q.focused = false;
      q.shortcut_pressed = false;
      q.shortcut_key = None;
      q.pending_high_surrogate = None;
      q.reset = false;
    }
    if let Ok(mut outputs) = platform_queue().lock() {
      outputs.clear();
    }
    CAPTURE.store(false, Ordering::Release);
  }
  let pending = PENDING_HOOK.swap(0, Ordering::AcqRel);
  if pending != 0 {
    let _ = UnhookWindowsHookEx(HHOOK(pending as _));
  }
  previous
}

pub(crate) unsafe extern "system" fn wndproc_hook(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
  while let Some(output) = take_platform_output(hwnd) {
    apply_platform_output(hwnd, output);
  }
  if msg == WM_ANDROMEDA_OUTPUT {
    return LRESULT(0);
  }
  let consumed = record_message(hwnd, msg, wparam.0, lparam.0);
  if consumed {
    return LRESULT(0);
  }
  let previous = if msg == WM_NCDESTROY {
    teardown_window(hwnd)
  } else {
    wndproc_originals()
      .lock()
      .ok()
      .and_then(|originals| originals.get(&(hwnd.0 as isize)).copied())
      .flatten()
  };
  CallWindowProcW(previous, hwnd, msg, wparam, lparam)
}

pub(crate) fn bind_target(hwnd: HWND) {
  if let Ok(mut q) = queue().lock() {
    if q.target == 0 {
      q.target = hwnd.0 as isize;
      WINDOW_GENERATION.fetch_add(1, Ordering::AcqRel);
      q.generation = WINDOW_GENERATION.load(Ordering::Acquire);
    }
  }
}

fn platform_queue() -> &'static Mutex<VecDeque<PlatformEnvelope>> {
  PLATFORM_QUEUE.get_or_init(|| Mutex::new(VecDeque::with_capacity(32)))
}

unsafe fn clipboard_write(hwnd: HWND, text: &str) -> bool {
  let units: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
  if OpenClipboard(Some(hwnd)).is_err() {
    return false;
  }
  let result = (|| {
    EmptyClipboard().ok()?;
    let memory = GlobalAlloc(GMEM_MOVEABLE, units.len() * std::mem::size_of::<u16>()).ok()?;
    let locked = GlobalLock(memory);
    if locked.is_null() {
      let _ = GlobalFree(Some(memory));
      return None;
    }
    std::ptr::copy_nonoverlapping(units.as_ptr() as *const u8, locked as *mut u8, units.len() * 2);
    let _ = GlobalUnlock(memory);
    if SetClipboardData(CF_UNICODETEXT.0 as u32, Some(HANDLE(memory.0))).is_err() {
      let _ = GlobalFree(Some(memory));
      return None;
    }
    Some(())
  })()
  .is_some();
  let _ = CloseClipboard();
  result
}

unsafe fn clipboard_read() -> Option<String> {
  if OpenClipboard(None).is_err() {
    return None;
  }
  let result = (|| {
    let handle = GetClipboardData(CF_UNICODETEXT.0 as u32).ok()?;
    let size = GlobalSize(HGLOBAL(handle.0));
    if size < 2 || size % 2 != 0 || size / 2 > 64 * 1024 {
      return None;
    }
    let locked = GlobalLock(HGLOBAL(handle.0));
    if locked.is_null() {
      return None;
    }
    let text = decode_utf16_clipboard(locked as *const u16, size);
    let _ = GlobalUnlock(HGLOBAL(handle.0));
    text
  })();
  let _ = CloseClipboard();
  result
}

unsafe fn decode_utf16_clipboard(pointer: *const u16, size: usize) -> Option<String> {
  if size < 2 || size % 2 != 0 || size / 2 > 64 * 1024 {
    return None;
  }
  let units = std::slice::from_raw_parts(pointer, size / 2);
  let end = units.iter().position(|unit| *unit == 0)?;
  String::from_utf16(&units[..end]).ok()
}

unsafe fn apply_platform_output(hwnd: HWND, output: egui::PlatformOutput) {
  for command in output.commands {
    if let egui::OutputCommand::CopyText(text) = command {
      let _ = clipboard_write(hwnd, &text);
    }
  }
  #[allow(deprecated)]
  if !output.copied_text.is_empty() {
    let _ = clipboard_write(hwnd, &output.copied_text);
  }
  if let Some(ime) = output.ime {
    let context = ImmGetContext(hwnd);
    if !context.is_invalid() {
      let cursor = ime.cursor_rect;
      let scale = pixels_per_point(hwnd);
      let x = (cursor.left() * scale).round() as i32;
      let y = (cursor.bottom() * scale).round() as i32;
      let form = COMPOSITIONFORM {
        dwStyle: CFS_POINT,
        ptCurrentPos: POINT { x, y },
        rcArea: RECT::default()
      };
      let _ = ImmSetCompositionWindow(context, &form);
      let candidate = CANDIDATEFORM {
        dwIndex: 0,
        dwStyle: CFS_CANDIDATEPOS,
        ptCurrentPos: POINT { x, y },
        rcArea: RECT::default()
      };
      let _ = ImmSetCandidateWindow(context, &candidate);
      let _ = ImmReleaseContext(hwnd, context);
    }
  }
  if !CAPTURE.load(Ordering::Acquire) {
    return;
  }
  if output.cursor_icon == egui::CursorIcon::None {
    SetCursor(None);
  } else {
    let cursor_id = match output.cursor_icon {
      egui::CursorIcon::PointingHand => IDC_HAND,
      egui::CursorIcon::Text => IDC_IBEAM,
      _ => IDC_ARROW
    };
    if let Ok(cursor) = LoadCursorW(None, cursor_id) {
      SetCursor(Some(cursor));
    }
  }
}

pub(crate) fn window_generation(hwnd: HWND) -> Option<u64> {
  if BOUND_HWND.load(Ordering::Acquire) == hwnd.0 as isize {
    Some(WINDOW_GENERATION.load(Ordering::Acquire))
  } else {
    None
  }
}

pub(crate) fn marshal_platform_output(hwnd: HWND, generation: u64, output: egui::PlatformOutput) {
  if window_generation(hwnd) != Some(generation) {
    return;
  }
  if let Ok(mut queue) = platform_queue().lock() {
    if queue.len() == 32 {
      queue.pop_front();
    }
    queue.push_back(PlatformEnvelope {
      hwnd: hwnd.0 as isize,
      generation,
      output
    });
  }
  unsafe {
    let _ = PostMessageW(Some(hwnd), WM_ANDROMEDA_OUTPUT, WPARAM(0), LPARAM(0));
  }
}

/// The future HWND-thread dispatcher drains this queue; the render thread never
/// performs HWND-bound clipboard/cursor/IME work directly.
pub(crate) fn take_platform_output(hwnd: HWND) -> Option<egui::PlatformOutput> {
  let generation = window_generation(hwnd)?;
  let mut queue = platform_queue().lock().ok()?;
  while let Some(envelope) = queue.pop_front() {
    if envelope.hwnd == hwnd.0 as isize && envelope.generation == generation {
      return Some(envelope.output);
    }
  }
  None
}

unsafe fn ime_string(hwnd: HWND, kind: windows::Win32::UI::Input::Ime::IME_COMPOSITION_STRING) -> Option<String> {
  let context = ImmGetContext(hwnd);
  if context.is_invalid() {
    return None;
  }
  let bytes = ImmGetCompositionStringW(context, kind, None, 0);
  if bytes <= 0 {
    let _ = ImmReleaseContext(hwnd, context);
    return Some(String::new());
  }
  let mut data = vec![0u16; (bytes as usize + 1) / 2];
  let copied = ImmGetCompositionStringW(context, kind, Some(data.as_mut_ptr() as *mut _), bytes as u32);
  let _ = ImmReleaseContext(hwnd, context);
  if copied < 0 {
    return None;
  }
  String::from_utf16(&data[..(copied as usize / 2)]).ok()
}

unsafe fn ime_composition(hwnd: HWND, lparam: isize) -> Vec<egui::ImeEvent> {
  let mut events = Vec::new();
  if lparam as u32 & GCS_RESULTSTR.0 != 0 {
    if let Some(text) = ime_string(hwnd, GCS_RESULTSTR) {
      events.push(egui::ImeEvent::Commit(text));
    }
  }
  if lparam as u32 & GCS_COMPSTR.0 != 0 {
    if let Some(text) = ime_string(hwnd, GCS_COMPSTR) {
      events.push(egui::ImeEvent::Preedit(text));
    }
  }
  events
}

/// Called by the WndProc hook. It never invokes egui, waits for Present, or calls a
/// plugin. The cached capture switch is intentionally off by default.
pub(crate) fn record_message(hwnd: HWND, message: u32, wparam: usize, lparam: isize) -> bool {
  let visible = crate::ui::control::main_window_visible();
  let key_message = matches!(message, WM_KEYDOWN | WM_KEYUP | WM_SYSKEYDOWN | WM_SYSKEYUP);
  let lifecycle = matches!(message, WM_SETFOCUS | WM_KILLFOCUS | WM_DPICHANGED);
  let selected = matches!(
    message,
    WM_MOUSEMOVE |
      WM_LBUTTONDOWN |
      WM_LBUTTONUP |
      WM_RBUTTONDOWN |
      WM_RBUTTONUP |
      WM_MOUSEWHEEL |
      WM_KEYDOWN |
      WM_KEYUP |
      WM_SYSKEYDOWN |
      WM_SYSKEYUP |
      WM_CHAR |
      WM_IME_STARTCOMPOSITION |
      WM_IME_ENDCOMPOSITION |
      WM_IME_COMPOSITION |
      WM_KILLFOCUS |
      WM_SETFOCUS |
      WM_DPICHANGED
  );
  let os_generation = queue().lock().ok().map(|q| q.generation);
  let paste_text = if visible &&
    message == WM_KEYDOWN &&
    wparam as u32 == VK_V &&
    queue().lock().ok().is_some_and(|q| q.modifiers.ctrl)
  {
    unsafe { clipboard_read() }
  } else {
    None
  };
  let ime_events = if visible && message == WM_IME_COMPOSITION {
    unsafe { ime_composition(hwnd, lparam) }
  } else {
    Vec::new()
  };
  if let Ok(mut q) = queue().lock() {
    let capture = sync_capture_locked(&mut q);
    if os_generation.is_some_and(|generation| generation != 0 && generation != q.generation) {
      return false;
    }
    if q.target != 0 && q.target != hwnd.0 as isize {
      return false;
    }
    if q.target == 0 {
      q.target = hwnd.0 as isize;
    }
    let shortcut_up = (message == WM_KEYUP || message == WM_SYSKEYUP) &&
      q.shortcut_pressed &&
      q.shortcut_key == Some(wparam as u32) &&
      key_message;
    let shortcut_repeat = (message == WM_KEYDOWN || message == WM_SYSKEYDOWN) &&
      q.shortcut_pressed &&
      q.shortcut_key == Some(wparam as u32);
    if key_message {
      let key = wparam as u32;
      if matches!(key, 0x10 | 0x11 | 0x12 | 0x5B | 0x5C) {
        update_modifier(&mut q.modifiers, key, message == WM_KEYDOWN || message == WM_SYSKEYDOWN);
      }
    }
    if shortcut_repeat {
      return true;
    }
    let shortcut_down = (message == WM_KEYDOWN || message == WM_SYSKEYDOWN) &&
      crate::ui::control::shortcut_matches(wparam as u32, q.modifiers.ctrl, q.modifiers.alt, q.modifiers.shift);
    if shortcut_down {
      q.shortcut_pressed = true;
      q.shortcut_key = Some(wparam as u32);
      if lparam & (1 << 30) == 0 {
        crate::ui::control::toggle_main_window();
      }
      sync_capture_locked(&mut q);
      return true;
    }
    if shortcut_up {
      q.shortcut_pressed = false;
      q.shortcut_key = None;
      return true;
    }
    if matches!(message, WM_KEYUP | WM_SYSKEYUP) {
      let key = wparam as u32;
      if q.suppressed_keys.iter().any(|held| *held == key) {
        q.suppressed_keys.retain(|held| *held != key);
        return true;
      }
      if q.game_pressed.iter().any(|held| *held == key) {
        q.game_pressed.retain(|held| *held != key);
        return false;
      }
    }
    if !capture && matches!(message, WM_KEYDOWN | WM_SYSKEYDOWN) {
      let key = wparam as u32;
      if q.suppressed_keys.contains(&key) {
        return true;
      }
      if !q.game_pressed.contains(&key) {
        q.game_pressed.push(key);
      }
      return false;
    }
    if capture && matches!(message, WM_KEYDOWN | WM_SYSKEYDOWN) && q.game_pressed.contains(&(wparam as u32)) {
      return false;
    }
    let mouse_button = match message {
      WM_LBUTTONDOWN | WM_LBUTTONUP => Some(egui::PointerButton::Primary),
      WM_RBUTTONDOWN | WM_RBUTTONUP => Some(egui::PointerButton::Secondary),
      _ => None
    };
    if let Some(button) = mouse_button {
      let down = matches!(message, WM_LBUTTONDOWN | WM_RBUTTONDOWN);
      if !down && q.suppressed_buttons.contains(&button) {
        q.suppressed_buttons.retain(|held| *held != button);
        return true;
      }
      if !down && q.game_buttons.contains(&button) {
        q.game_buttons.retain(|held| *held != button);
        return false;
      }
      if !capture && down {
        if q.suppressed_buttons.contains(&button) {
          return true;
        }
        if !q.game_buttons.contains(&button) {
          q.game_buttons.push(button);
        }
        return false;
      }
      if capture && down && q.game_buttons.contains(&button) {
        return false;
      }
    }
    let event = if !capture && !lifecycle {
      None
    } else {
      match message {
        WM_MOUSEMOVE => Some(InputEvent::Move((lparam as i16) as f32, ((lparam >> 16) as i16) as f32)),
        WM_LBUTTONDOWN => Some(InputEvent::Button(
          egui::PointerButton::Primary,
          true,
          q.last_pos.x,
          q.last_pos.y
        )),
        WM_LBUTTONUP => Some(InputEvent::Button(
          egui::PointerButton::Primary,
          false,
          q.last_pos.x,
          q.last_pos.y
        )),
        WM_RBUTTONDOWN => Some(InputEvent::Button(
          egui::PointerButton::Secondary,
          true,
          q.last_pos.x,
          q.last_pos.y
        )),
        WM_RBUTTONUP => Some(InputEvent::Button(
          egui::PointerButton::Secondary,
          false,
          q.last_pos.x,
          q.last_pos.y
        )),
        WM_MOUSEWHEEL => Some(InputEvent::Wheel((((wparam >> 16) as i16) as f32) / 120.0)),
        WM_KEYDOWN => {
          let key = wparam as u32;
          if q.modifiers.ctrl {
            match key {
              VK_C => Some(InputEvent::Copy),
              VK_X => Some(InputEvent::Cut),
              VK_V => paste_text.map(InputEvent::Paste),
              _ => None
            }
          } else {
            if !q.pressed.contains(&key) {
              q.pressed.push(key);
            }
            update_modifier(&mut q.modifiers, key, true);
            Some(InputEvent::Key(true, key))
          }
        }
        WM_KEYUP | WM_SYSKEYUP => {
          let key = wparam as u32;
          q.pressed.retain(|pressed| *pressed != key);
          update_modifier(&mut q.modifiers, key, false);
          Some(InputEvent::Key(false, key))
        }
        WM_CHAR => {
          let unit = wparam as u16;
          if unit < 0x20 && unit != 0x09 {
            q.pending_high_surrogate = None;
            return capture;
          }
          if (0xD800..=0xDBFF).contains(&unit) {
            q.pending_high_surrogate = Some(unit);
            None
          } else if (0xDC00..=0xDFFF).contains(&unit) {
            q.pending_high_surrogate
              .take()
              .and_then(|high| char::from_u32(0x10000 + (((high as u32) - 0xD800) << 10) + (unit as u32 - 0xDC00)))
              .map(|text| InputEvent::Text(text.to_string()))
          } else {
            q.pending_high_surrogate = None;
            char::from_u32(unit as u32).map(|text| InputEvent::Text(text.to_string()))
          }
        }
        WM_IME_STARTCOMPOSITION => Some(InputEvent::Ime(vec![egui::ImeEvent::Enabled])),
        WM_IME_ENDCOMPOSITION => Some(InputEvent::Ime(vec![egui::ImeEvent::Disabled])),
        WM_IME_COMPOSITION => Some(InputEvent::Ime(ime_events)),
        WM_SYSKEYDOWN => {
          let key = wparam as u32;
          if !q.pressed.contains(&key) {
            q.pressed.push(key);
          }
          update_modifier(&mut q.modifiers, key, true);
          Some(InputEvent::Key(true, key))
        }
        WM_SETFOCUS => {
          q.focused = true;
          Some(InputEvent::Focus(true))
        }
        WM_KILLFOCUS => {
          let releases = q
            .pressed
            .drain(..)
            .map(|key| InputEvent::Key(false, key))
            .collect::<Vec<_>>();
          for release in releases {
            if q.events.len() == CAPACITY {
              q.events.pop_front();
              q.reset = true;
            }
            q.events.push_back(release);
          }
          let buttons = q.pressed_buttons.drain(..).collect::<Vec<_>>();
          let last_pos = q.last_pos;
          for button in buttons {
            if q.events.len() == CAPACITY {
              q.events.pop_front();
              q.reset = true;
            }
            q.events
              .push_back(InputEvent::Button(button, false, last_pos.x, last_pos.y));
          }
          q.modifiers = egui::Modifiers::default();
          q.focused = false;
          q.shortcut_pressed = false;
          q.shortcut_key = None;
          q.game_pressed.clear();
          q.game_buttons.clear();
          q.suppressed_keys.clear();
          q.suppressed_buttons.clear();
          Some(InputEvent::Focus(false))
        }
        WM_DPICHANGED => Some(InputEvent::Reset),
        _ => None
      }
    };
    if let Some(event) = event {
      if let InputEvent::Move(x, y) = event.clone() {
        q.last_pos = Pos2::new(x, y);
      }
      if let InputEvent::Button(button, pressed, _, _) = event.clone() {
        if pressed {
          if !q.pressed_buttons.contains(&button) {
            q.pressed_buttons.push(button);
          }
        } else {
          q.pressed_buttons.retain(|held| *held != button);
        }
      }
      if q.events.len() == CAPACITY {
        q.reset_keys = q.pressed.clone();
        q.reset_buttons = q.pressed_buttons.clone();
        q.events.clear();
        q.reset = true;
      }
      q.events.push_back(event);
    }
  }
  crate::ui::control::main_window_visible() && selected && !lifecycle
}

pub(crate) fn set_capture(enabled: bool) {
  CAPTURE.store(enabled, Ordering::Relaxed);
  if enabled {
    crate::ui::control::show_main_window();
  } else {
    crate::ui::control::hide_main_window();
    if let Ok(mut q) = queue().lock() {
      q.modifiers = egui::Modifiers::default();
      q.shortcut_pressed = false;
      q.shortcut_key = None;
    }
  }
}

fn sync_capture_locked(q: &mut Queue) -> bool {
  let next = crate::ui::control::main_window_visible();
  let previous = CAPTURE.swap(next, Ordering::AcqRel);
  if previous && !next {
    for key in q.pressed.drain(..) {
      q.suppressed_keys.push(key);
      if map_vk(key).is_some() {
        q.events.push_back(InputEvent::Key(false, key));
      }
    }
    let last_pos = q.last_pos;
    for button in q.pressed_buttons.drain(..) {
      q.suppressed_buttons.push(button);
      q.events
        .push_back(InputEvent::Button(button, false, last_pos.x, last_pos.y));
    }
    q.pending_high_surrogate = None;
    q.events.push_back(InputEvent::Reset);
  }
  next
}

pub(crate) fn take_input(hwnd: HWND) -> RawInput {
  let mut input = RawInput::default();
  let Ok(mut q) = queue().lock() else { return input };
  sync_capture_locked(&mut q);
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
      InputEvent::Move(x, y) => input.events.push(Event::PointerMoved(Pos2::new(x, y))),
      InputEvent::Button(button, down, x, y) => input.events.push(Event::PointerButton {
        pos: Pos2::new(x, y),
        button,
        pressed: down,
        modifiers: input.modifiers
      }),
      InputEvent::Text(text) => input.events.push(Event::Text(text)),
      InputEvent::Copy => input.events.push(Event::Copy),
      InputEvent::Cut => input.events.push(Event::Cut),
      InputEvent::Paste(text) => input.events.push(Event::Paste(text)),
      InputEvent::Ime(events) => input.events.extend(events.into_iter().map(Event::Ime)),
      InputEvent::Focus(focused) => input.focused = focused,
      InputEvent::Wheel(y) => input.events.push(Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: egui::vec2(0.0, y),
        modifiers: input.modifiers
      }),
      InputEvent::Reset => input.events.push(Event::PointerGone),
      // VK-to-egui mapping is intentionally left to the platform integration lane;
      // retaining the event here still makes overflow/reset and ordering testable.
      InputEvent::Key(pressed, vk) => {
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
  input.time = Some(START.get_or_init(Instant::now).elapsed().as_secs_f64());
  input
}

fn update_modifier(modifiers: &mut egui::Modifiers, vk: u32, down: bool) {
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
      scale: pixels_per_point(hwnd)
    })
  }
}

pub(crate) fn pixels_per_point(hwnd: HWND) -> f32 {
  type GetDpi = unsafe extern "system" fn(HWND) -> u32;
  unsafe {
    let Some(module) = GetModuleHandleA(PCSTR(b"user32.dll\0".as_ptr())).ok() else {
      return 1.0;
    };
    let Some(address) = GetProcAddress(module, PCSTR(b"GetDpiForWindow\0".as_ptr())) else {
      return 1.0;
    };
    let dpi: GetDpi = std::mem::transmute(address);
    dpi(hwnd).max(96) as f32 / 96.0
  }
}

#[derive(Default)]
pub(crate) struct Win32Backend;

#[cfg(test)]
mod tests {
  use super::*;
  use andromeda_common::config::UiShortcut;
  use std::str::FromStr;
  use std::sync::atomic::AtomicU32;
  use windows::Win32::Foundation::{HINSTANCE, LPARAM, WPARAM};
  use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, HWND_MESSAGE, MSG, PostMessageW,
    PostQuitMessage, SendMessageW, WM_CLOSE
  };
  use windows_core::PCWSTR;

  const WM_TEST_ORIGINAL: u32 = 0x8000 + 0x71;
  static ORIGINAL_MESSAGES: AtomicU32 = AtomicU32::new(0);
  struct BackendTestGuard(std::sync::MutexGuard<'static, ()>);
  impl Drop for BackendTestGuard {
    fn drop(&mut self) {
      crate::ui::control::hide_main_window();
      CAPTURE.store(false, Ordering::Release);
      if let Ok(mut q) = queue().lock() {
        q.target = 0;
        q.generation = 0;
        q.events.clear();
        q.pressed.clear();
        q.pressed_buttons.clear();
        q.game_pressed.clear();
        q.game_buttons.clear();
        q.suppressed_keys.clear();
        q.suppressed_buttons.clear();
        q.reset_keys.clear();
        q.reset_buttons.clear();
        q.modifiers = egui::Modifiers::default();
        q.pending_high_surrogate = None;
        q.focused = false;
        q.shortcut_pressed = false;
        q.shortcut_key = None;
        q.reset = false;
      }
      if let Ok(mut outputs) = platform_queue().lock() {
        outputs.clear();
      }
      BOUND_HWND.store(0, Ordering::Release);
      PENDING_HOOK.store(0, Ordering::Release);
      ORIGINAL_MESSAGES.store(0, Ordering::Release);
    }
  }
  fn test_lock() -> BackendTestGuard {
    let guard = crate::ui::control::test_lock();
    BackendTestGuard(guard)
  }

  unsafe extern "system" fn test_wndproc(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if message == WM_TEST_ORIGINAL || message == WM_SETFOCUS {
      ORIGINAL_MESSAGES.fetch_add(1, Ordering::Release);
    }
    if message == WM_CLOSE {
      unsafe {
        let _ = DestroyWindow(hwnd);
        PostQuitMessage(0);
      }
      return LRESULT(0);
    }
    unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
  }

  #[test]
  fn bounded_queue_emits_reset_instead_of_stuck_input() {
    let _guard = test_lock();
    let hwnd = HWND(std::ptr::null_mut());
    set_capture(true);
    let _ = take_input(hwnd);
    for _ in 0..=CAPACITY {
      record_message(hwnd, WM_MOUSEMOVE, 0, 0);
    }
    let input = take_input(hwnd);
    assert!(input.events.iter().any(|event| matches!(event, Event::PointerGone)));
    set_capture(false);
  }

  #[test]
  fn pointer_button_uses_last_cursor_position() {
    let _guard = test_lock();
    let hwnd = HWND(std::ptr::null_mut());
    set_capture(true);
    let _ = take_input(hwnd);
    let packed = (20i16 as u16 as usize) | ((30i16 as u16 as usize) << 16);
    record_message(hwnd, WM_MOUSEMOVE, 0, packed as isize);
    record_message(hwnd, WM_LBUTTONDOWN, 0, 0);
    let input = take_input(hwnd);
    assert!(
      input.events.iter().any(
        |event| matches!(event, Event::PointerButton { pos, pressed: true, .. } if pos.x == 20.0 && pos.y == 30.0)
      )
    );
    set_capture(false);
  }

  #[test]
  fn configured_shortcut_toggles_visibility_without_repeat_oscillation() {
    let _guard = test_lock();
    crate::ui::control::configure_shortcut(UiShortcut::from_str("F12").unwrap());
    set_capture(false);
    let hwnd = HWND(std::ptr::null_mut());
    record_message(hwnd, WM_KEYDOWN, 0x7B, 0);
    assert!(CAPTURE.load(Ordering::Acquire));
    record_message(hwnd, WM_KEYDOWN, 0x7B, 1 << 30);
    assert!(CAPTURE.load(Ordering::Acquire));
    record_message(hwnd, WM_KEYUP, 0x7B, 0);
    record_message(hwnd, WM_KEYDOWN, 0x7B, 0);
    assert!(!CAPTURE.load(Ordering::Acquire));
  }

  #[test]
  fn configured_modifier_shortcut_requires_exact_modifiers() {
    let _guard = test_lock();
    crate::ui::control::configure_shortcut(UiShortcut::from_str("Ctrl+Shift+F10").unwrap());
    crate::ui::control::hide_main_window();
    let hwnd = HWND(std::ptr::null_mut());
    record_message(hwnd, WM_KEYDOWN, 0x11, 0);
    record_message(hwnd, WM_KEYDOWN, 0x10, 0);
    record_message(hwnd, WM_KEYDOWN, 0x79, 0);
    assert!(crate::ui::control::main_window_visible());
    record_message(hwnd, WM_KEYDOWN, 0x79, 1 << 30);
    assert!(crate::ui::control::main_window_visible());
    record_message(hwnd, WM_KEYUP, 0x79, 0);
    record_message(hwnd, WM_KEYUP, 0x10, 0);
    record_message(hwnd, WM_KEYUP, 0x11, 0);
    crate::ui::control::hide_main_window();
    record_message(hwnd, WM_KEYDOWN, 0x79, 0);
    assert!(!crate::ui::control::main_window_visible());
  }

  #[test]
  fn owned_shortcut_repeat_and_release_remain_consumed_after_modifier_release() {
    let _guard = test_lock();
    crate::ui::control::configure_shortcut(UiShortcut::from_str("Ctrl+Shift+F10").unwrap());
    crate::ui::control::show_main_window();
    let hwnd = HWND(std::ptr::null_mut());
    let _ = take_input(hwnd);
    record_message(hwnd, WM_KEYDOWN, 0x11, 0);
    record_message(hwnd, WM_KEYDOWN, 0x10, 0);
    assert!(record_message(hwnd, WM_KEYDOWN, 0x79, 0));
    assert!(!crate::ui::control::main_window_visible());
    record_message(hwnd, WM_KEYUP, 0x10, 0);
    record_message(hwnd, WM_KEYUP, 0x11, 0);
    assert!(record_message(hwnd, WM_KEYDOWN, 0x79, 1 << 30));
    assert!(record_message(hwnd, WM_KEYUP, 0x79, 0));
    assert!(!queue().lock().unwrap().game_pressed.contains(&0x79));
    assert!(!record_message(hwnd, WM_KEYDOWN, 0x79, 0));
    assert!(queue().lock().unwrap().game_pressed.contains(&0x79));
    assert!(!record_message(hwnd, WM_KEYUP, 0x79, 0));
  }

  #[test]
  fn capture_transition_preserves_game_and_ui_input_ownership() {
    let _guard = test_lock();
    let hwnd = HWND(std::ptr::null_mut());
    crate::ui::control::show_main_window();
    let _ = take_input(hwnd);
    let packed = (12i16 as u16 as usize) | ((18i16 as u16 as usize) << 16);
    assert!(record_message(hwnd, WM_MOUSEMOVE, 0, packed as isize));
    assert!(record_message(hwnd, WM_LBUTTONDOWN, 0, 0));
    assert!(
      take_input(hwnd)
        .events
        .iter()
        .any(|event| matches!(event, Event::PointerButton { pressed: true, .. }))
    );
    crate::ui::control::hide_main_window();
    let released = take_input(hwnd);
    assert!(
      released
        .events
        .iter()
        .any(|event| matches!(event, Event::PointerButton { pressed: false, .. }))
    );
    assert!(record_message(hwnd, WM_LBUTTONUP, 0, 0));
    crate::ui::control::show_main_window();
    let _ = take_input(hwnd);
    crate::ui::control::hide_main_window();
    assert!(!record_message(hwnd, WM_KEYDOWN, 0x25, 0));
    crate::ui::control::show_main_window();
    let _ = take_input(hwnd);
    assert!(!record_message(hwnd, WM_KEYUP, 0x25, 0));
    crate::ui::control::hide_main_window();
    crate::ui::control::configure_shortcut(UiShortcut::from_str("F12").unwrap());
    crate::ui::control::show_main_window();
    let _ = take_input(hwnd);
    record_message(hwnd, WM_KEYDOWN, 0x26, 0);
    record_message(hwnd, WM_KEYDOWN, 0x7B, 0);
    assert!(!crate::ui::control::main_window_visible());
    assert!(
      take_input(hwnd)
        .events
        .iter()
        .any(|event| matches!(event, Event::Key { pressed: false, .. }))
    );
    assert!(record_message(hwnd, WM_KEYUP, 0x26, 0));
    assert!(!record_message(HWND(1 as *mut std::ffi::c_void), WM_KEYDOWN, 0x25, 0));
  }

  #[test]
  fn clipboard_unicode_round_trip() {
    let _guard = test_lock();
    let hwnd = HWND(std::ptr::null_mut());
    let value = "Andromeda ✓ 日本語 😀";
    assert!(unsafe { clipboard_write(hwnd, value) });
    assert_eq!(unsafe { clipboard_read() }.as_deref(), Some(value));
  }

  #[test]
  fn malformed_clipboard_payloads_are_rejected_without_overread() {
    let _guard = test_lock();
    let small = [b'A' as u16];
    let unterminated = [b'A' as u16, b'B' as u16];
    assert!(unsafe { decode_utf16_clipboard(small.as_ptr(), 2) }.is_none());
    assert!(unsafe { decode_utf16_clipboard(unterminated.as_ptr(), 4) }.is_none());
    assert!(unsafe { decode_utf16_clipboard(small.as_ptr(), 3) }.is_none());
  }

  #[test]
  fn stale_platform_output_is_dropped_before_rebind_output_applies() {
    let _guard = test_lock();
    let hwnd = HWND(1 as *mut std::ffi::c_void);
    BOUND_HWND.store(hwnd.0 as isize, Ordering::Release);
    WINDOW_GENERATION.store(10, Ordering::Release);
    marshal_platform_output(hwnd, 10, egui::PlatformOutput::default());
    WINDOW_GENERATION.store(11, Ordering::Release);
    assert!(take_platform_output(hwnd).is_none());
    marshal_platform_output(hwnd, 11, egui::PlatformOutput::default());
    assert!(take_platform_output(hwnd).is_some());
    BOUND_HWND.store(0, Ordering::Release);
    if let Ok(mut outputs) = platform_queue().lock() {
      outputs.clear();
    }
  }

  #[test]
  fn keyboard_paste_copy_cut_become_egui_events() {
    let _guard = test_lock();
    let hwnd = HWND(std::ptr::null_mut());
    set_capture(true);
    assert!(unsafe { clipboard_write(hwnd, "paste ✓") });
    record_message(hwnd, WM_KEYDOWN, 0x11, 0);
    record_message(hwnd, WM_KEYDOWN, VK_V as usize, 0);
    record_message(hwnd, WM_KEYDOWN, VK_C as usize, 0);
    record_message(hwnd, WM_KEYDOWN, VK_X as usize, 0);
    record_message(hwnd, WM_KEYUP, 0x11, 0);
    let input = take_input(hwnd);
    assert!(
      input
        .events
        .iter()
        .any(|event| matches!(event, Event::Paste(text) if text == "paste ✓"))
    );
    assert!(input.events.iter().any(|event| matches!(event, Event::Copy)));
    assert!(input.events.iter().any(|event| matches!(event, Event::Cut)));
    set_capture(false);
  }

  #[test]
  fn ime_lifecycle_fixture_becomes_egui_ime_events_without_wm_char_duplication() {
    let _guard = test_lock();
    let hwnd = HWND(std::ptr::null_mut());
    set_capture(true);
    record_message(hwnd, WM_IME_STARTCOMPOSITION, 0, 0);
    record_message(hwnd, WM_IME_COMPOSITION, 0, 0);
    record_message(hwnd, WM_IME_ENDCOMPOSITION, 0, 0);
    let input = take_input(hwnd);
    assert!(
      input
        .events
        .iter()
        .any(|event| matches!(event, Event::Ime(egui::ImeEvent::Enabled)))
    );
    assert!(
      input
        .events
        .iter()
        .any(|event| matches!(event, Event::Ime(egui::ImeEvent::Disabled)))
    );
    assert!(!input.events.iter().any(|event| matches!(event, Event::Text(_))));
    set_capture(false);
  }

  #[test]
  fn real_window_thread_handshake_installs_once_and_chains_original_proc() {
    let _guard = test_lock();
    let (ready_tx, ready_rx) = std::sync::mpsc::channel();
    let (ack_tx, ack_rx) = std::sync::mpsc::channel();
    *INSTALL_ACK.get_or_init(|| Mutex::new(None)).lock().unwrap() = Some(ack_tx);
    let window_thread = std::thread::spawn(move || unsafe {
      static CLASS: [u16; 7] = [
        b'B' as u16,
        b'U' as u16,
        b'T' as u16,
        b'T' as u16,
        b'O' as u16,
        b'N' as u16,
        0
      ];
      let instance = windows::Win32::System::LibraryLoader::GetModuleHandleW(None).unwrap();
      let hwnd = CreateWindowExW(
        Default::default(),
        PCWSTR(CLASS.as_ptr()),
        PCWSTR(CLASS.as_ptr()),
        Default::default(),
        0,
        0,
        160,
        120,
        Some(HWND_MESSAGE),
        None,
        Some(HINSTANCE(instance.0)),
        None
      )
      .unwrap();
      let previous = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, test_wndproc as usize as isize);
      assert_ne!(previous, 0);
      ready_tx.send(hwnd.0 as usize).unwrap();
      let mut message = MSG::default();
      while GetMessageW(&mut message, None, 0, 0).0 > 0 {
        DispatchMessageW(&message);
      }
    });
    let hwnd = HWND(ready_rx.recv().unwrap() as *mut std::ffi::c_void);
    unsafe {
      request_wndproc_install(hwnd);
    }
    if ack_rx.recv_timeout(std::time::Duration::from_secs(2)).is_err() {
      unsafe {
        PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)).unwrap();
      }
      window_thread.join().unwrap();
      panic!("WH_GETMESSAGE HWND-thread installation acknowledgement timed out");
    }
    assert_eq!(BOUND_HWND.load(Ordering::Acquire), hwnd.0 as isize);
    unsafe {
      SendMessageW(hwnd, WM_SETFOCUS, Some(WPARAM(0)), Some(LPARAM(0)));
      SendMessageW(hwnd, WM_TEST_ORIGINAL, Some(WPARAM(0)), Some(LPARAM(0)));
      PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)).unwrap();
    }
    assert_eq!(ORIGINAL_MESSAGES.load(Ordering::Acquire), 2);
    window_thread.join().unwrap();
    assert_eq!(BOUND_HWND.load(Ordering::Acquire), 0);
    BOUND_HWND.store(0, Ordering::Release);
    PENDING_HOOK.store(0, Ordering::Release);
    ORIGINAL_MESSAGES.store(0, Ordering::Release);
  }
}
