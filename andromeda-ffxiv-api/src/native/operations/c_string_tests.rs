use super::super::support::{
  ModuleIdentity, NativeExecutionContext, NativeProvider, ProviderError, Signature, TargetDomain
};
use super::c_string::{CStringError, CStringPointer, decode_utf8, scan_bounded};

struct MemoryProvider {
  bytes: Vec<u8>
}

impl MemoryProvider {
  fn new() -> Self {
    let mut bytes = vec![0u8; 64];
    bytes[0..8].copy_from_slice(&0x1010u64.to_le_bytes());
    bytes[16..22].copy_from_slice(b"copy\0x");
    bytes[24..28].copy_from_slice(&[0b1010_0000, 0b0000_0001, 0, 0]);
    Self { bytes }
  }
}

impl NativeProvider for MemoryProvider {
  fn identity(&self) -> ModuleIdentity {
    ModuleIdentity::default()
  }

  fn generation(&self) -> u64 {
    1
  }

  fn read_exact(&self, address: u64, output: &mut [u8]) -> Result<(), ProviderError> {
    let start = usize::try_from(address.checked_sub(0x1000).ok_or(ProviderError::ReadFailed)?)
      .map_err(|_| ProviderError::ReadFailed)?;
    let end = start.checked_add(output.len()).ok_or(ProviderError::ReadFailed)?;
    let source = self.bytes.get(start..end).ok_or(ProviderError::ReadFailed)?;
    output.copy_from_slice(source);
    Ok(())
  }

  fn find_signature(&self, _signature: &Signature<'_>) -> Result<Vec<u64>, ProviderError> {
    Ok(Vec::new())
  }

  fn is_readable(&self, address: u64, length: u64) -> bool {
    let start = address
      .checked_sub(0x1000)
      .and_then(|value| usize::try_from(value).ok());
    start
      .and_then(|start| {
        usize::try_from(length)
          .ok()
          .and_then(|length| start.checked_add(length))
      })
      .is_some_and(|end| end <= self.bytes.len())
  }

  fn is_executable(&self, _address: u64, _domain: TargetDomain) -> bool {
    false
  }
}

#[test]
fn copied_scan_is_bounded_and_stops_at_embedded_nul() {
  assert_eq!(scan_bounded(b"hello\0tail", 32).unwrap().as_bytes(), b"hello");
  assert_eq!(
    scan_bounded(b"hello\0tail", 3).unwrap_err(),
    CStringError::Unterminated { max_len: 3 }
  );
  assert_eq!(scan_bounded(b"abc", 3), Err(CStringError::Unterminated { max_len: 3 }));
}

#[test]
fn utf8_decode_reports_invalid_bytes_and_preserves_owned_copy() {
  let owned = scan_bounded("hé\0".as_bytes(), 8).unwrap();
  assert_eq!(owned.as_bytes(), "hé".as_bytes());
  assert_eq!(owned.to_string().unwrap(), "hé");
  assert_eq!(decode_utf8(&[0xff]), Err(core::str::from_utf8(&[0xff]).unwrap_err()));
  assert_eq!(owned.as_bytes(), "hé".as_bytes());
}

#[test]
fn pointer_wrapper_is_pointer_sized_and_does_not_dereference() {
  assert_eq!(core::mem::size_of::<CStringPointer>(), 8);
  assert!(!CStringPointer::null().has_value());
  assert_eq!(CStringPointer::from_address(0x1234).address(), 0x1234);
}

#[test]
fn native_copy_is_bounded_owned_and_mutation_does_not_touch_provider() {
  let provider = MemoryProvider::new();
  let context = unsafe { NativeExecutionContext::new(&provider) };
  let copied = CStringPointer::copy_from_slot(&context, 0x1000, 32).unwrap().unwrap();
  assert_eq!(copied.as_bytes(), b"copy");
  let mut mutated = copied.clone().into_bytes();
  mutated[0] = b'X';
  assert_eq!(copied.as_bytes(), b"copy");
}
