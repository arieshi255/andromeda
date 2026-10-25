#[path = "../../andromeda-ffxiv-api/src/native/support/mod.rs"]
mod support;

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use support::{
  CallError, ContextError, ModuleIdentity, NativeExecutionContext, NativeProvider, ProviderError, RelativeFollow,
  Signature, TargetDomain, Virtual1
};

/// Bounded synthetic provider for algorithm tests; never use as a production
/// execution-context provider.
#[derive(Default)]
struct MockProvider {
  bytes: RefCell<BTreeMap<u64, u8>>,
  matches: RefCell<Vec<u64>>,
  generation: Cell<u64>,
  identity: ModuleIdentity,
  executable: Vec<u64>,
  slot: u64,
  reads: Cell<u32>
}

impl MockProvider {
  fn put(&self, address: u64, bytes: &[u8]) {
    let mut storage = self.bytes.borrow_mut();
    for (offset, byte) in bytes.iter().copied().enumerate() {
      storage.insert(address + offset as u64, byte);
    }
  }
}

impl NativeProvider for MockProvider {
  fn identity(&self) -> ModuleIdentity {
    self.identity
  }
  fn generation(&self) -> u64 {
    self.generation.get()
  }
  fn read_exact(&self, address: u64, output: &mut [u8]) -> Result<(), ProviderError> {
    self.reads.set(self.reads.get() + 1);
    let storage = self.bytes.borrow();
    for (offset, byte) in output.iter_mut().enumerate() {
      *byte = *storage
        .get(&(address + offset as u64))
        .ok_or(ProviderError::ReadFailed)?;
    }
    Ok(())
  }
  fn find_signature(&self, _: &Signature<'_>) -> Result<Vec<u64>, ProviderError> {
    Ok(self.matches.borrow().clone())
  }
  fn is_readable(&self, address: u64, length: u64) -> bool {
    let storage = self.bytes.borrow();
    (0..length).all(|offset| storage.contains_key(&(address + offset)))
  }
  fn is_executable(&self, address: u64, _: TargetDomain) -> bool {
    self.executable.contains(&address)
  }
}

fn mock() -> MockProvider {
  let mut provider = MockProvider {
    generation: Cell::new(1),
    identity: ModuleIdentity {
      profile_id: 1,
      module_id: 1,
      image_base: 0x1000,
      image_size: 0x1000
    },
    ..Default::default()
  };
  provider.executable = vec![0x1000, 0x1010, 0x1020, 0x2000, 0x2010, 0x3000];
  provider
}

#[test]
fn relative_follow_uses_exact_auto_and_ordered_explicit_semantics() {
  let mut provider = mock();
  // Auto follows exactly one E8 hop, even when the target starts another E8.
  provider.put(0x1000, &[0xe8, 0x0b, 0, 0, 0]);
  provider.put(0x1010, &[0xe8, 0, 0, 0, 0]);
  provider.put(0x1020, &[0x90]);
  provider.matches.replace(vec![0x1000]);
  // SAFETY: MockProvider is a bounded synthetic provider used only here.
  let context = unsafe { NativeExecutionContext::new(&provider) };
  let signature = Signature::new(&[0xe8], &[0xff]).with_follow(RelativeFollow::Auto);
  assert_eq!(
    context
      .resolve_signature(&signature, TargetDomain::MainExecutable)
      .unwrap()
      .address(),
    0x1010
  );

  // Explicit offsets are ordered and recomputed from each current address:
  // 0x1000 + 1 + 4 + 0xb = 0x1010, then
  // 0x1010 + 2 + 4 + 0xa = 0x1020.
  provider.put(0x1010, &[0xe9, 0, 0x0a, 0, 0, 0]);
  let offsets = [1u16, 2u16];
  assert_eq!(
    support::follow_relative(
      0x1000,
      RelativeFollow::Explicit { offsets: &offsets },
      |address, out| {
        provider
          .read_exact(address, out)
          .map_err(|_| support::RelativeError::ReadFailed)
      }
    )
    .unwrap(),
    0x1020
  );

  let mut bytes = [0u8; 4];
  bytes.copy_from_slice(&(-0x20i32).to_le_bytes());
  provider.put(0x2010, &bytes);
  assert_eq!(
    support::follow_relative(0x2010, RelativeFollow::Explicit { offsets: &[0] }, |address, out| {
      provider
        .read_exact(address, out)
        .map_err(|_| support::RelativeError::ReadFailed)
    })
    .unwrap(),
    0x1ff4
  );

  provider.put(u64::MAX - 3, &[0, 0, 0, 0]);
  assert_eq!(
    support::follow_relative(
      u64::MAX - 3,
      RelativeFollow::Explicit { offsets: &[0] },
      |address, out| {
        provider
          .read_exact(address, out)
          .map_err(|_| support::RelativeError::ReadFailed)
      }
    ),
    Err(support::RelativeError::AddressOverflow)
  );

  provider.put(0, &(-5i32).to_le_bytes());
  assert_eq!(
    support::follow_relative(0, RelativeFollow::Explicit { offsets: &[0] }, |address, out| {
      provider
        .read_exact(address, out)
        .map_err(|_| support::RelativeError::ReadFailed)
    }),
    Err(support::RelativeError::NegativeAddress)
  );
}

#[test]
fn ambiguous_and_stale_targets_fail_closed() {
  let mut provider = mock();
  provider.matches.replace(vec![0x1000, 0x1010]);
  // SAFETY: MockProvider is a bounded synthetic provider used only here.
  let context = unsafe { NativeExecutionContext::new(&provider) };
  let signature = Signature::new(&[0x90], &[0xff]);
  assert_eq!(
    context.resolve_signature(&signature, TargetDomain::MainExecutable),
    Err(ContextError::AmbiguousSignature)
  );
  provider.generation.set(2);
  assert_eq!(context.ensure_live(), Err(ContextError::StaleGeneration));
}

#[test]
fn static_pointer_is_reread_and_null_is_not_resolution_failure() {
  let mut provider = mock();
  provider.slot = 0x3000;
  let slot = provider.slot;
  provider.put(slot, &0u64.to_le_bytes());
  provider.put(0x3000, &0u64.to_le_bytes());
  provider.executable.push(0x2010);
  // SAFETY: MockProvider is a bounded synthetic provider used only here.
  let context = unsafe { NativeExecutionContext::new(&provider) };
  assert_eq!(context.static_target(slot, true).unwrap(), None);
  // 0x4000 is readable synthetic data but deliberately not executable.
  provider.put(0x4000, &[0xab]);
  provider.put(slot, &0x4000u64.to_le_bytes());
  assert_eq!(context.static_target(slot, true).unwrap().unwrap().address(), 0x4000);

  // Signature resolution also has a data-only route: the matched slot is
  // readable but deliberately absent from the executable allowlist.
  provider.matches.replace(vec![slot]);
  let signature = Signature::new(&[0x90], &[0xff]);
  assert_eq!(context.resolve_signature_data(&signature, 8).unwrap().address(), slot);
}

#[test]
fn virtual_wrapper_rejects_cross_context_before_memory_reads() {
  let provider_a = mock();
  let context_a = unsafe { NativeExecutionContext::new(&provider_a) };
  let wrapper = Virtual1::<u8, i64, i64>::new(&context_a, 0x5000, 0, 0, TargetDomain::MainExecutable).unwrap();

  let provider_b = mock();
  let context_b = unsafe { NativeExecutionContext::new(&provider_b) };
  let reads_before = provider_b.reads.get();
  assert_eq!(
    unsafe { wrapper.call(&context_b, 1) },
    Err(CallError::Context(ContextError::StaleGeneration))
  );
  assert_eq!(provider_b.reads.get(), reads_before);
}
