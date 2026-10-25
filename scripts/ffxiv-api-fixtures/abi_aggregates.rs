#[path = "../../andromeda-ffxiv-api/src/native/support/mod.rs"]
pub mod native_support;

pub mod native {
  pub use crate::native_support as support;
}

pub mod fixture {
  #[repr(C)]
  pub struct Fixture {
    pub value: u32
  }

  #[repr(C)]
  #[derive(Clone, Copy, Debug, PartialEq)]
  pub struct Small {
    pub a: u16,
    pub b: u16
  }

  #[repr(C)]
  #[derive(Clone, Copy, Debug, PartialEq)]
  pub struct Large {
    pub a: u32,
    pub b: u32,
    pub c: u32
  }

  #[repr(transparent)]
  #[derive(Clone, Copy, Debug, PartialEq)]
  pub struct Mode(pub u8);
}

use std::ptr;

unsafe extern "C" {
  fn abi_small(object: *mut fixture::Fixture, value: fixture::Small) -> fixture::Small;
  fn abi_small_free(value: fixture::Small) -> fixture::Small;
  fn abi_large(object: *mut fixture::Fixture, value: fixture::Large) -> fixture::Large;
  fn abi_mode(object: *mut fixture::Fixture, value: fixture::Mode) -> fixture::Mode;
  fn abi_mixed(object: *mut fixture::Fixture, integer: u32, real: f32, tail: u64) -> u64;
  fn abi_callback(
    object: *mut fixture::Fixture,
    callback: Option<unsafe extern "win64" fn(*mut fixture::Large, u32)>
  ) -> fixture::Mode;
  fn fixture_object() -> *mut fixture::Fixture;
  fn fixture_small_member_address() -> usize;
  fn fixture_large_member_address() -> usize;
  fn fixture_free_large_address() -> usize;
}

struct FixtureProvider;

impl native::support::NativeProvider for FixtureProvider {
  fn identity(&self) -> native::support::ModuleIdentity {
    native::support::ModuleIdentity {
      profile_id: 0x2026,
      module_id: 0xab1,
      image_base: 0,
      image_size: 0
    }
  }

  fn generation(&self) -> u64 {
    1
  }

  fn read_exact(&self, address: u64, output: &mut [u8]) -> Result<(), native::support::ProviderError> {
    if address == 0 || output.len() > 4096 {
      return Err(native::support::ProviderError::ReadFailed);
    }
    unsafe {
      ptr::copy_nonoverlapping(address as *const u8, output.as_mut_ptr(), output.len());
    }
    Ok(())
  }

  fn find_signature(
    &self,
    signature: &native::support::Signature<'_>
  ) -> Result<Vec<u64>, native::support::ProviderError> {
    let address = match signature.bytes().first().copied() {
      Some(0x48) => unsafe { abi_large as *const () as usize as u64 },
      Some(0x51) => unsafe { abi_small_free as *const () as usize as u64 },
      Some(0x52) => unsafe { fixture_large_member_address() as u64 },
      Some(0x53) => unsafe { abi_mode as *const () as usize as u64 },
      Some(0x54) => unsafe { abi_callback as *const () as usize as u64 },
      Some(0x55) => unsafe { abi_mixed as *const () as usize as u64 },
      Some(0x56) => unsafe { fixture_free_large_address() as u64 },
      Some(0x57) => unsafe { fixture_small_member_address() as u64 },
      _ => return Err(native::support::ProviderError::Unavailable)
    };
    Ok(vec![address])
  }

  fn is_readable(&self, address: u64, length: u64) -> bool {
    address != 0 && length <= 4096
  }
  fn is_executable(&self, address: u64, _domain: native::support::TargetDomain) -> bool {
    address != 0
  }
}

include!(env!("FFXIV_API_PROJECTED_CALLABLES"));
include!(env!("FFXIV_API_PROJECTED_CALLS"));

fn main() {
  let provider = FixtureProvider;
  // SAFETY: this fixture provider exposes only the explicitly mapped fixture
  // entry points and raw object reads; it is not a production native provider.
  let context = unsafe { native::support::NativeExecutionContext::new(&provider) };
  unsafe {
    run_generated(&context);
  }
  println!("abi aggregate fixture: integer carriers, indirect by-value, sret, enum, and aggregate callback passed");
}
