use std::{fmt, slice, str};

/// A borrowed UTF-8 string passed across the bootstrap/payload ABI.
///
/// The pointed-to bytes are owned by the caller and must remain valid for the
/// duration of the entrypoint call. A null pointer is valid only when `len` is
/// zero.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct StartupStr {
  pub ptr: *const u8,
  pub len: usize
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StartupStrError {
  NullPointerWithNonZeroLength,
  TooLong,
  InvalidUtf8
}

impl fmt::Display for StartupStrError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::NullPointerWithNonZeroLength => write!(f, "startup string has a null pointer with non-zero length"),
      Self::TooLong => write!(f, "startup string length exceeds the supported span limit"),
      Self::InvalidUtf8 => write!(f, "startup string is not valid UTF-8")
    }
  }
}

impl StartupStr {
  /// Copies the borrowed string into owned storage after validating its span.
  ///
  /// # Safety
  ///
  /// For a non-empty string, `ptr..ptr + len` must be a readable byte span for
  /// the duration of this call. The span must not exceed `isize::MAX` bytes.
  pub unsafe fn to_owned(self) -> Result<String, StartupStrError> {
    if self.len == 0 {
      return Ok(String::new());
    }
    if self.len > isize::MAX as usize {
      return Err(StartupStrError::TooLong);
    }
    if self.ptr.is_null() {
      return Err(StartupStrError::NullPointerWithNonZeroLength);
    }

    let bytes = unsafe { slice::from_raw_parts(self.ptr, self.len) };
    str::from_utf8(bytes)
      .map(str::to_owned)
      .map_err(|_| StartupStrError::InvalidUtf8)
  }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct StartupConfig {
  pub process_name: StartupStr,
  pub version: StartupStr
}

#[cfg(test)]
mod tests {
  use super::{StartupStr, StartupStrError};

  #[test]
  fn null_empty_span_is_accepted() {
    let value = StartupStr::default();
    assert_eq!(unsafe { value.to_owned() }.unwrap(), "");
  }

  #[test]
  fn null_non_empty_span_is_rejected() {
    let value = StartupStr {
      ptr: std::ptr::null(),
      len: 1
    };
    assert_eq!(
      unsafe { value.to_owned() },
      Err(StartupStrError::NullPointerWithNonZeroLength)
    );
  }

  #[test]
  fn invalid_utf8_is_rejected() {
    let bytes = [0xff];
    let value = StartupStr {
      ptr: bytes.as_ptr(),
      len: bytes.len()
    };
    assert_eq!(unsafe { value.to_owned() }, Err(StartupStrError::InvalidUtf8));
  }

  #[test]
  fn oversized_span_is_rejected() {
    let value = StartupStr {
      ptr: std::ptr::dangling(),
      len: isize::MAX as usize + 1
    };
    assert_eq!(unsafe { value.to_owned() }, Err(StartupStrError::TooLong));
  }

  #[test]
  fn valid_span_is_copied() {
    let bytes = b"fixture.exe";
    let value = StartupStr {
      ptr: bytes.as_ptr(),
      len: bytes.len()
    };
    assert_eq!(unsafe { value.to_owned() }.unwrap(), "fixture.exe");
  }
}
