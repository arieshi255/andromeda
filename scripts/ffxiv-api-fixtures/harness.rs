#[path = "../../andromeda-ffxiv-api/src/native/support/mod.rs"]
pub mod native_support;

pub mod native {
  pub use crate::native_support as support;
}

use native::support;

use std::ptr;

use support::{ModuleIdentity, NativeExecutionContext, NativeProvider, ProviderError, TargetDomain};

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pair {
  integer: i64,
  real: f64
}

#[repr(C)]
struct Object {
  value: i64
}

#[repr(C)]
struct Fixture {
  value: i64,
  bytes: [u8; 40]
}

unsafe extern "C" {
  fn fixture_mixed(a: i64, b: f64, c: i64, d: i64, e: i64, f: i64) -> i64;
  fn fixture_member(object: *mut Object, a: i64, b: i64) -> i64;
  fn fixture_scalar3(object: *mut Object, a: i64, b: f64, c: i64) -> i64;
  fn fixture_bool(value: u8, other: u8) -> u8;
  fn fixture_enum_widths(mode8: u8, mode16: u16, mode32: u32, mode64: u64) -> u64;
  fn fixture_pointer_wrapper(pointer: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
  fn fixture_pair(value: Pair) -> Pair;
  fn fixture_callback(callback: unsafe extern "win64" fn(i64) -> i64, value: i64) -> i64;
  fn fixture_nullable_callback(callback: Option<unsafe extern "win64" fn(i64) -> i64>, value: i64) -> i64;
  fn fixture_return_callback(
    callback: Option<unsafe extern "win64" fn(i64) -> i64>
  ) -> Option<unsafe extern "win64" fn(i64) -> i64>;
  fn fixture_virtual_object(primary: i64, secondary: i64) -> *mut u8;
  fn fixture_switch_primary(object: *mut u8);
  fn fixture_free_virtual_object(object: *mut u8);
  fn fixture_is_executable(address: usize) -> i32;
  fn fixture_mixed_address() -> usize;
  fn fixture_member_address() -> usize;
  fn fixture_generated_member_address() -> usize;
  fn fixture_scalar3_address() -> usize;
  fn fixture_bool_address() -> usize;
  fn fixture_pair_address() -> usize;
  fn fixture_callback_address() -> usize;
  fn fixture_nullable_callback_address() -> usize;
  fn fixture_return_callback_address() -> usize;
  fn fixture_register_callback_address() -> usize;
  fn fixture_invoke_registered_address() -> usize;
  fn fixture_unregister_callback_address() -> usize;
  fn fixture_quiesce_callback_address() -> usize;
  fn fixture_static_slot_address() -> usize;
  fn fixture_static_data_address() -> usize;
}

/// Synthetic-only provider. It is intentionally not suitable for production:
/// its executable policy is an explicit fixture allowlist and its reads are
/// raw process-pointer copies.
struct FixtureProvider {
  generation: u64,
  identity: ModuleIdentity,
  callback_address: u64
}

impl NativeProvider for FixtureProvider {
  fn identity(&self) -> ModuleIdentity {
    self.identity
  }
  fn generation(&self) -> u64 {
    self.generation
  }
  fn read_exact(&self, address: u64, output: &mut [u8]) -> Result<(), ProviderError> {
    if address == 0 {
      return Err(ProviderError::ReadFailed);
    }
    unsafe {
      ptr::copy_nonoverlapping(address as *const u8, output.as_mut_ptr(), output.len());
    }
    Ok(())
  }
  fn find_signature(&self, signature: &support::Signature<'_>) -> Result<Vec<u64>, ProviderError> {
    match signature.bytes().first().copied() {
      Some(0x4a) => Ok(vec![unsafe { fixture_generated_member_address() as u64 }]),
      Some(0x48) => Ok(vec![unsafe { fixture_member_address() as u64 }]),
      Some(0x49) => Ok(vec![unsafe { fixture_scalar3_address() as u64 }]),
      Some(0xbb) => Ok(vec![unsafe { fixture_static_slot_address() as u64 }]),
      Some(0xd0) => Ok(vec![unsafe { fixture_register_callback_address() as u64 }]),
      Some(0xd1) => Ok(vec![unsafe { fixture_invoke_registered_address() as u64 }]),
      Some(0xd2) => Ok(vec![unsafe { fixture_unregister_callback_address() as u64 }]),
      Some(0xd3) => Ok(vec![unsafe { fixture_quiesce_callback_address() as u64 }]),
      _ => Err(ProviderError::Unavailable)
    }
  }
  fn is_readable(&self, address: u64, length: u64) -> bool {
    address != 0 && length <= 4096
  }
  fn is_executable(&self, address: u64, domain: TargetDomain) -> bool {
    match domain {
      TargetDomain::Callback => address == self.callback_address,
      TargetDomain::MainExecutable | TargetDomain::RetainedModule => unsafe {
        fixture_is_executable(address as usize) != 0
      }
    }
  }
}

unsafe extern "win64" fn callback(value: i64) -> i64 {
  value * 2
}

pub struct RetainedCallbackState {
  pub counter: i64,
  pub drop_count: *mut u32
}

impl Drop for RetainedCallbackState {
  fn drop(&mut self) {
    unsafe {
      *self.drop_count += 1;
    }
  }
}

/// SAFETY: the registration fixture keeps this code and its userdata alive
/// through the later invocation, unregister, and single-thread quiescence.
pub unsafe extern "win64" fn retained_callback(value: i64, userdata: *mut core::ffi::c_void) -> i64 {
  let state = unsafe { &mut *(userdata.cast::<RetainedCallbackState>()) };
  state.counter += value;
  state.counter
}

include!(env!("FFXIV_API_GENERATED"));
include!(env!("FFXIV_API_CALLS"));

fn main() {
  let provider = FixtureProvider {
    generation: 7,
    identity: ModuleIdentity {
      profile_id: 0x2026,
      module_id: 0xfeed,
      image_base: 0,
      image_size: 0
    },
    callback_address: callback as *const () as usize as u64
  };
  // SAFETY: this fixture provider retains its synthetic module and explicitly
  // validates every fixture code address; it is not a production provider.
  let context = unsafe { NativeExecutionContext::new(&provider) };
  let target = |address| context.validate_target(address, TargetDomain::RetainedModule).unwrap();

  let mixed =
    support::Direct6::<i64, f64, i64, i64, i64, i64, i64>::new(target(unsafe { fixture_mixed_address() as u64 }));
  assert_eq!(unsafe { mixed.call(&context, 1, 2.0, 3, 4, 5, 6).unwrap() }, 21);

  let object = Box::into_raw(Box::new(Object { value: 10 }));
  let member = support::Member2::<Object, i64, i64, i64>::new(target(unsafe { fixture_member_address() as u64 }));
  assert_eq!(unsafe { member.call(&context, object, 4, 5).unwrap() }, 19);
  drop(unsafe { Box::from_raw(object) });

  let bool_call = support::Direct2::<u8, u8, u8>::new(target(unsafe { fixture_bool_address() as u64 }));
  assert_eq!(unsafe { bool_call.call(&context, 1, 2).unwrap() }, 1);
  assert_eq!(unsafe { fixture_enum_widths(1, 2, 3, 4) }, 10);
  let pointer = 0x1234usize as *mut core::ffi::c_void;
  assert_eq!(unsafe { fixture_pointer_wrapper(pointer) }, pointer);

  let pair = support::Direct1::<Pair, Pair>::new(target(unsafe { fixture_pair_address() as u64 }));
  assert_eq!(
    unsafe { pair.call(&context, Pair { integer: 4, real: 1.5 }).unwrap() },
    Pair { integer: 11, real: 3.0 }
  );
  let callback_call = support::CallbackCaller1::<i64, i64>::new(target(unsafe { fixture_callback_address() as u64 }));
  let callback_target = context
    .validate_target(callback as *const () as usize as u64, TargetDomain::Callback)
    .unwrap();
  let callback_wrapper = support::Callback1::<i64, i64>::new(callback_target);
  assert_eq!(
    unsafe { callback_call.call(&context, &callback_wrapper, 9).unwrap() },
    21
  );
  assert_eq!(unsafe { fixture_nullable_callback(None, 9) }, -1);
  let returned = unsafe { fixture_return_callback(Some(callback)) }.expect("callback return should be non-null");
  assert_eq!(unsafe { returned(11) }, 22);

  let object = unsafe { fixture_virtual_object(30, 40) };
  let primary =
    support::Virtual1::<u8, i64, i64>::new(&context, object as u64, 0, 0, TargetDomain::RetainedModule).unwrap();
  assert_eq!(unsafe { primary.call(&context, 5).unwrap() }, 35);
  unsafe {
    fixture_switch_primary(object);
  }
  assert_eq!(unsafe { primary.call(&context, 5).unwrap() }, 135);
  let secondary =
    support::Virtual1::<u8, i64, i64>::new(&context, object as u64, 32, 0, TargetDomain::RetainedModule).unwrap();
  assert_eq!(unsafe { secondary.call(&context, 5).unwrap() }, 45);
  unsafe {
    fixture_free_virtual_object(object);
  }

  let generated_member_object = Box::into_raw(Box::new(Fixture {
    value: 10,
    bytes: [0; 40]
  }));
  let generated_virtual_object = unsafe { fixture_virtual_object(30, 40) } as *mut Fixture;
  unsafe {
    run_generated(
      &context,
      generated_member_object,
      generated_virtual_object,
      fixture_static_data_address() as u64
    );
  }
  drop(unsafe { Box::from_raw(generated_member_object) });
  unsafe {
    fixture_free_virtual_object(generated_virtual_object as *mut u8);
  }

  println!(
    "ffxiv-api callable fixture: mixed/member/bool/enum-width/pointer-wrapper/callback/primary+secondary virtual passed"
  );
}
