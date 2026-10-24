use super::super::capture::*;
use super::super::clipboard::*;
use super::super::ime::*;
use super::super::input::*;
use super::super::output::*;
use super::super::state::*;
use super::super::window::*;
use super::support::*;
use egui::{Event, Pos2};
use std::str::FromStr;
use std::sync::Mutex;
use std::sync::atomic::Ordering;
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, POINT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
  CreateWindowExW, DispatchMessageW, GWLP_WNDPROC, GetMessageW, HWND_MESSAGE, MSG, PostMessageW, SendMessageW,
  SetWindowLongPtrW, WM_CLOSE
};
use windows_core::PCWSTR;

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
