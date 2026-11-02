//! Candidate-only positive ABI fixture for generated PrintMessage.
//!
//! This test consumes the emitted candidate wrapper, candidate metadata, and
//! candidate hook association unchanged.  Its provider is deliberately a
//! controlled fixture provider; it is not production profile authorization.

use crate::native::candidate_hooks::Binding_bbac454dc957Fn;
use crate::native::candidate_metadata::{self, Binding_bbac454dc957};
use crate::native::client::system::string::Utf8String;
use crate::native::client::ui::misc::{LogInfo, RaptureLogModule};
use crate::native::support::{
  Admission, AdmissionGuard, BindingProfile, ModuleIdentity, NativeExecutionContext, NativeProvider, ProviderError,
  Signature, TargetDomain
};
use std::sync::atomic::{AtomicU64, Ordering};

const PROFILE_ID: u64 = 0x4348_4154_4e41_5449;
const MODULE_ID: u64 = 0x4646_585f_4d41_494e;
const HIGH_LOG_INFO: u16 = 0xf3a5;
const NEGATIVE_TIMESTAMP: i32 = -0x12345;

#[link(name = "ffxiv_chat_native", kind = "static")]
unsafe extern "C" {
  fn fixture_chat_reset() -> i32;
  fn fixture_chat_signature_address() -> usize;
  fn fixture_chat_original_address() -> usize;
  fn fixture_chat_probe(out: *mut u64);
  fn fixture_chat_readable(address: usize, length: usize) -> i32;
  fn fixture_chat_executable(address: usize) -> i32;
}

#[derive(Default, Debug)]
struct Observed {
  values: [u64; 14]
}

fn observed() -> Observed {
  let mut result = Observed::default();
  unsafe { fixture_chat_probe(result.values.as_mut_ptr()) };
  result
}

static PROFILE: BindingProfile = BindingProfile::new(PROFILE_ID, candidate_metadata::CANDIDATE_ENTRIES);

struct FixtureProvider {
  generation: AtomicU64,
  admission: Admission
}

impl FixtureProvider {
  fn new() -> Self {
    PROFILE
      .validate()
      .expect("selected candidate metadata must be a valid profile");
    Self {
      generation: AtomicU64::new(1),
      admission: Admission::new()
    }
  }
}

impl NativeProvider for FixtureProvider {
  fn identity(&self) -> ModuleIdentity {
    ModuleIdentity {
      profile_id: PROFILE_ID,
      module_id: MODULE_ID,
      image_base: 1,
      image_size: u32::MAX as u64
    }
  }

  fn generation(&self) -> u64 {
    self.generation.load(Ordering::Acquire)
  }

  fn read_exact(&self, address: u64, output: &mut [u8]) -> Result<(), ProviderError> {
    if !self.is_readable(address, output.len() as u64) {
      return Err(ProviderError::ReadFailed);
    }
    unsafe { core::ptr::copy_nonoverlapping(address as *const u8, output.as_mut_ptr(), output.len()) };
    Ok(())
  }

  fn find_signature(&self, signature: &Signature<'_>) -> Result<Vec<u64>, ProviderError> {
    let address = unsafe { fixture_chat_signature_address() } as u64;
    if !self.is_readable(address, signature.bytes().len() as u64) {
      return Err(ProviderError::ScanFailed);
    }
    let bytes = unsafe { core::slice::from_raw_parts(address as *const u8, signature.bytes().len()) };
    if signature.matches(bytes) {
      Ok(vec![address])
    } else {
      Err(ProviderError::ScanFailed)
    }
  }

  fn is_readable(&self, address: u64, length: u64) -> bool {
    unsafe { fixture_chat_readable(address as usize, length as usize) != 0 }
  }

  fn is_executable(&self, address: u64, _: TargetDomain) -> bool {
    unsafe { fixture_chat_executable(address as usize) != 0 }
  }

  fn binding_profile(&self) -> Result<&BindingProfile, ProviderError> {
    Ok(&PROFILE)
  }

  fn admit(&self) -> Result<AdmissionGuard, ProviderError> {
    self.admission.admit().map_err(|_| ProviderError::Unavailable)
  }
}

#[repr(C, align(8))]
struct OpaqueUtf8Storage([u8; 8]);

#[test]
fn selected_print_message_wrapper_and_typed_hook_preserve_raw_abi() {
  assert_eq!(unsafe { fixture_chat_reset() }, 1);
  let provider = FixtureProvider::new();
  let context = unsafe { NativeExecutionContext::new(&provider) };
  assert_eq!(core::mem::size_of::<LogInfo>(), 2);
  assert_eq!(core::mem::align_of::<LogInfo>(), 2);

  let receiver = Box::into_raw(Box::new([0u8; 8])).cast::<RaptureLogModule>();
  let sender_storage = Box::into_raw(Box::new(OpaqueUtf8Storage([0; 8])));
  let message_storage = Box::into_raw(Box::new(OpaqueUtf8Storage([0; 8])));
  let sender = sender_storage.cast::<Utf8String>();
  let message = message_storage.cast::<Utf8String>();
  assert_ne!(sender as usize, message as usize);

  let wrapper_result = unsafe {
    RaptureLogModule::print_message_bbac454dc9(
      receiver,
      &context,
      LogInfo { value: HIGH_LOG_INFO },
      sender,
      message,
      NEGATIVE_TIMESTAMP,
      0
    )
  }
  .expect("selected generated wrapper must invoke the fixture original");
  assert_eq!(wrapper_result, 0xc0de_1234);
  let first = observed();
  assert_eq!(first.values[0], 1);
  assert_eq!(first.values[1], receiver as usize as u64);
  assert_eq!(first.values[2], sender as usize as u64);
  assert_eq!(first.values[3], message as usize as u64);
  assert_ne!(first.values[2], first.values[3]);
  assert_eq!(first.values[4], u64::from(HIGH_LOG_INFO));
  assert_eq!(first.values[5], (NEGATIVE_TIMESTAMP as i64) as u64);
  assert_eq!(first.values[6], 0);
  assert_eq!(first.values[7], u64::from(HIGH_LOG_INFO));
  assert_eq!(first.values[11], 0);
  assert_eq!(first.values[13], 1, "C aggregate preserved the high LogInfo bit");

  let hook = context
    .prepare_hook::<Binding_bbac454dc957>(None)
    .expect("selected typed hook must resolve");
  assert_eq!(hook.revalidate(&context).unwrap() as usize, unsafe {
    fixture_chat_original_address()
  });
  let original: Binding_bbac454dc957Fn = unsafe { core::mem::transmute(hook.revalidate(&context).unwrap() as usize) };
  let hook_result = unsafe {
    original(
      receiver,
      HIGH_LOG_INFO,
      sender.cast::<core::ffi::c_void>(),
      message.cast::<core::ffi::c_void>(),
      NEGATIVE_TIMESTAMP as u32,
      1
    )
  };
  assert_eq!(hook_result, 0xc0de_1234);
  let second = observed();
  assert_eq!(second.values[0], 2, "actual C original callback counter");
  assert_eq!(second.values[4], u64::from(HIGH_LOG_INFO));
  assert_eq!(second.values[5], (NEGATIVE_TIMESTAMP as i64) as u64);
  assert_eq!(second.values[6], 1);
  assert_eq!(second.values[11], 0);
  assert_eq!(second.values[12], 0xc0de_1234);
  assert_eq!(second.values[13], 1, "C aggregate preserved the high LogInfo bit");
  assert_eq!(second.values[8], first.values[2]);
  assert_eq!(second.values[9], first.values[3]);

  println!(
    "CHAT_NATIVE_BODY_DONE calls=2 log_info=0xf3a5 timestamp=-74565 silent=0,1 distinct_pointers=true return=0xc0de1234 hook_original=true"
  );
  drop(unsafe { Box::from_raw(receiver.cast::<[u8; 8]>()) });
  drop(unsafe { Box::from_raw(sender_storage) });
  drop(unsafe { Box::from_raw(message_storage) });
}
