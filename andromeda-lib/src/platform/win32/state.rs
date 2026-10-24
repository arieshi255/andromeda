//! Shared Win32 platform state.
//!
//! `QUEUE` is the single input owner: the HWND/WndProc thread is the producer
//! and the Present thread is the consumer. `INTERACTIVE_SNAPSHOT` and
//! `PLATFORM_QUEUE` are generation-stamped, mutex-protected handoff state.
//! Lock nesting is operation-specific: `bind_target` and DPI invalidation use
//! `QUEUE -> INTERACTIVE_SNAPSHOT`, ordinary message reads use snapshot then
//! `QUEUE`, and teardown clears snapshot before draining `QUEUE`. No platform
//! helper invokes egui, plugin code, or waits while holding either lock.

use std::{
  collections::VecDeque,
  sync::{
    Mutex, OnceLock,
    atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering}
  },
  time::Instant
};

use egui::Pos2;
use windows::Win32::{Foundation::HWND, UI::WindowsAndMessaging::WNDPROC};

pub(super) const CAPACITY: usize = 512;
pub(super) const WM_MOUSEMOVE: u32 = 0x0200;
pub(super) const WM_LBUTTONDOWN: u32 = 0x0201;
pub(super) const WM_LBUTTONUP: u32 = 0x0202;
pub(super) const WM_KEYDOWN: u32 = 0x0100;
pub(super) const WM_KEYUP: u32 = 0x0101;
pub(super) const WM_SYSKEYDOWN: u32 = 0x0104;
pub(super) const WM_SYSKEYUP: u32 = 0x0105;
pub(super) const WM_CHAR: u32 = 0x0102;
pub(super) const WM_SETFOCUS: u32 = 0x0007;
pub(super) const WM_KILLFOCUS: u32 = 0x0008;
pub(super) const WM_RBUTTONDOWN: u32 = 0x0204;
pub(super) const WM_RBUTTONUP: u32 = 0x0205;
pub(super) const WM_MOUSEWHEEL: u32 = 0x020A;
pub(super) const WM_DPICHANGED: u32 = 0x02E0;
pub(super) const WM_ANDROMEDA_BIND: u32 = 0x8000 + 0x3A;
pub(super) const VK_C: u32 = 0x43;
pub(super) const VK_V: u32 = 0x56;
pub(super) const VK_X: u32 = 0x58;
pub(super) const WM_IME_STARTCOMPOSITION: u32 = 0x010D;
pub(super) const WM_IME_ENDCOMPOSITION: u32 = 0x010E;
pub(super) const WM_IME_COMPOSITION: u32 = 0x010F;
pub(super) const WM_NCDESTROY: u32 = 0x0082;
pub(super) const WM_ANDROMEDA_OUTPUT: u32 = WM_ANDROMEDA_BIND + 1;

#[derive(Clone)]
pub(super) enum InputEvent {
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

pub(super) struct Queue {
  pub(super) target: isize,
  pub(super) generation: u64,
  pub(super) last_pos: Pos2,
  pub(super) pressed: Vec<u32>,
  pub(super) pressed_buttons: Vec<egui::PointerButton>,
  pub(super) game_pressed: Vec<u32>,
  pub(super) game_buttons: Vec<egui::PointerButton>,
  pub(super) suppressed_keys: Vec<u32>,
  pub(super) suppressed_buttons: Vec<egui::PointerButton>,
  pub(super) reset_keys: Vec<u32>,
  pub(super) reset_buttons: Vec<egui::PointerButton>,
  pub(super) modifiers: egui::Modifiers,
  pub(super) pending_high_surrogate: Option<u16>,
  pub(super) focused: bool,
  pub(super) shortcut_pressed: bool,
  pub(super) shortcut_key: Option<u32>,
  pub(super) events: VecDeque<InputEvent>,
  pub(super) reset: bool
}

pub(super) struct PlatformEnvelope {
  pub(super) hwnd: isize,
  pub(super) generation: u64,
  pub(super) output: egui::PlatformOutput
}

#[derive(Clone, Copy, Debug)]
pub(super) struct NativeInteractiveRect {
  pub(super) left: f32,
  pub(super) top: f32,
  pub(super) right: f32,
  pub(super) bottom: f32
}

#[derive(Clone, Debug)]
pub(super) struct InteractiveSnapshot {
  pub(super) hwnd: isize,
  pub(super) generation: u64,
  pub(super) regions: Vec<NativeInteractiveRect>,
  pub(super) wants_keyboard: bool
}

static QUEUE: OnceLock<Mutex<Queue>> = OnceLock::new();
static WNDPROC_ORIGINAL: OnceLock<Mutex<std::collections::HashMap<isize, WNDPROC>>> = OnceLock::new();
static PLATFORM_QUEUE: OnceLock<Mutex<VecDeque<PlatformEnvelope>>> = OnceLock::new();
static INTERACTIVE_SNAPSHOT: OnceLock<Mutex<Option<InteractiveSnapshot>>> = OnceLock::new();
pub(super) static CAPTURE: AtomicBool = AtomicBool::new(false);
pub(super) static START: OnceLock<Instant> = OnceLock::new();
pub(super) static PENDING_HOOK: AtomicIsize = AtomicIsize::new(0);
pub(super) static BOUND_HWND: AtomicIsize = AtomicIsize::new(0);
pub(super) static WINDOW_GENERATION: AtomicU64 = AtomicU64::new(1);

#[cfg(test)]
pub(super) static INSTALL_ACK: OnceLock<Mutex<Option<std::sync::mpsc::Sender<()>>>> = OnceLock::new();

pub(super) fn queue() -> &'static Mutex<Queue> {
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

pub(super) fn wndproc_originals() -> &'static Mutex<std::collections::HashMap<isize, WNDPROC>> {
  WNDPROC_ORIGINAL.get_or_init(|| Mutex::new(std::collections::HashMap::new()))
}

pub(super) fn platform_queue() -> &'static Mutex<VecDeque<PlatformEnvelope>> {
  PLATFORM_QUEUE.get_or_init(|| Mutex::new(VecDeque::with_capacity(32)))
}

pub(super) fn interactive_snapshot() -> &'static Mutex<Option<InteractiveSnapshot>> {
  INTERACTIVE_SNAPSHOT.get_or_init(|| Mutex::new(None))
}
