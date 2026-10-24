//! Win32 IME extraction and HWND-thread candidate placement.

use windows::Win32::{
  Foundation::{HWND, POINT, RECT},
  UI::Input::Ime::{
    CANDIDATEFORM, CFS_CANDIDATEPOS, CFS_POINT, COMPOSITIONFORM, GCS_COMPSTR, GCS_RESULTSTR, IME_COMPOSITION_STRING,
    ImmGetCompositionStringW, ImmGetContext, ImmReleaseContext, ImmSetCandidateWindow, ImmSetCompositionWindow
  }
};

pub(super) unsafe fn ime_string(hwnd: HWND, kind: IME_COMPOSITION_STRING) -> Option<String> {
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

pub(super) unsafe fn ime_composition(hwnd: HWND, lparam: isize) -> Vec<egui::ImeEvent> {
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

pub(super) unsafe fn apply_platform_ime(hwnd: HWND, output: &egui::PlatformOutput) {
  let Some(ime) = output.ime.as_ref() else { return };
  let context = ImmGetContext(hwnd);
  if context.is_invalid() {
    return;
  }
  let cursor = ime.cursor_rect;
  let scale = super::window::pixels_per_point(hwnd);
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
