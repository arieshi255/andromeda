//! Bounded Win32 Unicode clipboard operations.

use windows::Win32::System::DataExchange::{
  CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData
};
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::{
  Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND},
  System::Ole::CF_UNICODETEXT
};

pub(super) unsafe fn clipboard_write(hwnd: HWND, text: &str) -> bool {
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

pub(super) unsafe fn clipboard_read() -> Option<String> {
  #[cfg(test)]
  if let Some(value) = TEST_CLIPBOARD.with(|slot| slot.borrow().clone()) {
    return Some(value);
  }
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

#[cfg(test)]
thread_local! {
  static TEST_CLIPBOARD: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
pub(super) fn with_test_clipboard<T>(value: &str, operation: impl FnOnce() -> T) -> T {
  TEST_CLIPBOARD.with(|slot| {
    let previous = slot.replace(Some(value.to_owned()));
    struct Restore<'a>(&'a std::cell::RefCell<Option<String>>, Option<String>);
    impl Drop for Restore<'_> {
      fn drop(&mut self) {
        self.0.replace(self.1.take());
      }
    }
    let _restore = Restore(slot, previous);
    operation()
  })
}

pub(super) unsafe fn decode_utf16_clipboard(pointer: *const u16, size: usize) -> Option<String> {
  if size < 2 || size % 2 != 0 || size / 2 > 64 * 1024 {
    return None;
  }
  let units = std::slice::from_raw_parts(pointer, size / 2);
  let end = units.iter().position(|unit| *unit == 0)?;
  String::from_utf16(&units[..end]).ok()
}
