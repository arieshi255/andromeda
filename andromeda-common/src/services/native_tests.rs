use super::*;
use andromeda_abi::{AN_OK, AN_STATUS_INVALID_ARGUMENT};
use andromeda_native::TeardownResult;
use andromeda_native::support::{
  AbiContract, Binding, BindingEntry, BindingId, BindingProfile, BindingRoute, BindingSpec, CallingConvention,
  ContextError, DirectRoute, HiddenReturn, LayoutContract, ModuleIdentity, NativeExecutionContext, NativeProvider,
  ProviderError, ReceiverPlacement, RelativeFollow, Signature, StaticIndirection, StaticRoute, TargetDomain,
  ValueCarrier
};
use std::sync::{
  Arc,
  atomic::{AtomicUsize, Ordering}
};
use std::time::Instant;

const ABI: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
);
const LAYOUT: LayoutContract = LayoutContract::new(7, 4, 4, 4);
const ID_A: BindingId = BindingId::new("fixture-a", "Thing", "value", "() -> u32");
const ID_B: BindingId = BindingId::new("fixture-b", "Thing", "value", "() -> u32");
const AMBIGUOUS_SIGNATURE_MASK: &[u8; 32] = &[1; 32];

// Two deliberately retained copies give the ambiguous-signature tests a
// bounded, deterministic positive fixture in the real test module.  The
// module's MZ bytes are not suitable: Wine's mapped image contains more than
// the scanner's 8192-match bound.
#[unsafe(no_mangle)]
static AMBIGUOUS_SIGNATURE_ANCHOR_A: [u8; 32] =
  *b"\xd3\x7a\x91\x4c\xe2\x18\xb7\x56\x0f\xa9\xc4\x32\x8d\x61\xf0\xab\x76\x2e\xb8\x05\xe1\x93\x4a\xcc\x17\xd0\x6b\x3f\x88\xf2\x14\xa7";
#[unsafe(no_mangle)]
static AMBIGUOUS_SIGNATURE_ANCHOR_B: [u8; 32] =
  *b"\xd3\x7a\x91\x4c\xe2\x18\xb7\x56\x0f\xa9\xc4\x32\x8d\x61\xf0\xab\x76\x2e\xb8\x05\xe1\x93\x4a\xcc\x17\xd0\x6b\x3f\x88\xf2\x14\xa7";

const ENTRY_A: BindingEntry = BindingEntry::new(
  ID_A,
  ABI,
  LAYOUT,
  BindingRoute::Direct(DirectRoute {
    module_id: 11,
    signature: Signature::new(&AMBIGUOUS_SIGNATURE_ANCHOR_A, AMBIGUOUS_SIGNATURE_MASK),
    domain: TargetDomain::MainExecutable
  })
);
const ENTRY_B: BindingEntry = BindingEntry::new(
  ID_B,
  ABI,
  LAYOUT,
  BindingRoute::Direct(DirectRoute {
    module_id: 22,
    signature: Signature::new(&AMBIGUOUS_SIGNATURE_ANCHOR_A, AMBIGUOUS_SIGNATURE_MASK),
    domain: TargetDomain::MainExecutable
  })
);
static PROFILE_A: BindingProfile = BindingProfile::new(101, &[ENTRY_A]);
static PROFILE_B: BindingProfile = BindingProfile::new(202, &[ENTRY_B]);

const EXACT_MASK_ABI: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(64)
);
const EXACT_MASK_ID: BindingId = BindingId::new("fixture", "Type", "method", "() -> u64");

const STATIC_ROUTE_ABI: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(64)
);
const STATIC_ROUTE_ID: BindingId = BindingId::new("fixture", "StaticType", "data", "() -> bytes");
const BOUNDARY_ID: BindingId = BindingId::new("fixture", "BoundaryType", "data", "() -> bytes");

#[unsafe(no_mangle)]
static mut STATIC_ROUTE_ANCHOR: [u8; 16] = [0; 16];
#[unsafe(no_mangle)]
static mut STATIC_ROUTE_SLOT_A: u64 = 0;
#[unsafe(no_mangle)]
static mut STATIC_ROUTE_SLOT_B: u64 = 0;

#[repr(C, align(4096))]
struct BoundaryAnchor {
  prefix: [u8; 4095],
  bytes: [u8; 16]
}

#[unsafe(no_mangle)]
static mut STATIC_ROUTE_BOUNDARY: BoundaryAnchor = BoundaryAnchor {
  prefix: [0; 4095],
  bytes: [0; 16]
};

struct ExactMaskHookBinding;

impl Binding for ExactMaskHookBinding {
  const SPEC: BindingSpec = BindingSpec::new(
    EXACT_MASK_ID,
    andromeda_native::support::BindingKind::Direct,
    EXACT_MASK_ABI,
    LayoutContract::new(703, 8, 8, 8)
  );
}

struct AmbiguousHookBinding;

impl Binding for AmbiguousHookBinding {
  const SPEC: BindingSpec = BindingSpec::new(ID_A, andromeda_native::support::BindingKind::Direct, ABI, LAYOUT);
}

struct StaticRouteBinding;

impl Binding for StaticRouteBinding {
  const SPEC: BindingSpec = BindingSpec::new(
    STATIC_ROUTE_ID,
    andromeda_native::support::BindingKind::Static,
    STATIC_ROUTE_ABI,
    LayoutContract::new(704, 8, 8, 8)
  );
}

#[unsafe(naked)]
unsafe extern "system" fn exact_mask_fixture_target() -> u64 {
  core::arch::naked_asm!("mov rax, 0x1122334455667788", "mov eax, 0x11000022", "ret");
}

struct OwnedStaticData(*mut core::ffi::c_void);

impl Drop for OwnedStaticData {
  fn drop(&mut self) {
    unsafe {
      let _ = windows::Win32::System::Memory::VirtualFree(self.0, 0, windows::Win32::System::Memory::MEM_RELEASE);
    }
  }
}

fn write_relative_slot(anchor: u64, slot: u64) {
  let next = anchor.checked_add(12).expect("relative instruction end");
  let displacement = i128::from(slot) - i128::from(next);
  assert!(displacement >= i128::from(i32::MIN) && displacement <= i128::from(i32::MAX));
  let bytes = (displacement as i32).to_le_bytes();
  unsafe {
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), (anchor as *mut u8).add(8), bytes.len());
  }
}

fn write_pointer_slot(slot: u64, target: u64) {
  unsafe {
    (slot as *mut u64).write(target);
  }
}

fn write_owned_data(address: u64, value: [u8; 8]) {
  unsafe {
    std::ptr::copy_nonoverlapping(value.as_ptr(), address as *mut u8, value.len());
  }
}

fn read_owned_data(provider: &NativeServicesProvider<'static>, address: u64) -> [u8; 8] {
  let mut output = [0u8; 8];
  provider.read_exact(address, &mut output).expect("owned data read");
  output
}

/// These cache fixtures deliberately use data-section markers. Select raw
/// module scanning explicitly; production instruction bindings use .text.
struct ModuleScanFixture<'a>(&'a NativeServicesProvider<'static>);
impl NativeProvider for ModuleScanFixture<'_> {
  fn identity(&self) -> ModuleIdentity {
    self.0.identity()
  }
  fn generation(&self) -> u64 {
    self.0.generation()
  }
  fn read_exact(&self, address: u64, output: &mut [u8]) -> Result<(), ProviderError> {
    self.0.read_exact(address, output)
  }
  fn find_signature(&self, signature: &Signature<'_>) -> Result<Vec<u64>, ProviderError> {
    self.0.find_module_signature(signature)
  }
  fn is_readable(&self, address: u64, length: u64) -> bool {
    self.0.is_readable(address, length)
  }
  fn is_executable(&self, address: u64, domain: TargetDomain) -> bool {
    self.0.is_executable(address, domain)
  }
  fn binding_profile(&self) -> Result<&BindingProfile, ProviderError> {
    self.0.binding_profile()
  }
  fn admit(&self) -> Result<andromeda_native::support::AdmissionGuard, ProviderError> {
    self.0.admit()
  }
}

#[test]
fn provider_keeps_two_profiles_distinct_and_reads_real_module_memory() {
  let services = CommonServices::new();
  let (metadata_a, module_a) = services.open_module_retained(41, "").expect("module A");
  let (metadata_b, module_b) = services.open_module_retained(42, "").expect("module B");
  let anchor_a = &AMBIGUOUS_SIGNATURE_ANCHOR_A as *const [u8; 32] as usize as u64;
  let anchor_b = &AMBIGUOUS_SIGNATURE_ANCHOR_B as *const [u8; 32] as usize as u64;
  assert!(anchor_a >= metadata_a.base && anchor_a + 32 <= metadata_a.base + metadata_a.size);
  assert!(anchor_b >= metadata_a.base && anchor_b + 32 <= metadata_a.base + metadata_a.size);
  let auth_a = unsafe {
    VerifiedNativeIdentity::from_verified_build(ModuleIdentity {
      profile_id: PROFILE_A.profile_id,
      module_id: 11,
      image_base: metadata_a.base,
      image_size: metadata_a.size
    })
  };
  let auth_b = unsafe {
    VerifiedNativeIdentity::from_verified_build(ModuleIdentity {
      profile_id: PROFILE_B.profile_id,
      module_id: 22,
      image_base: metadata_b.base,
      image_size: metadata_b.size
    })
  };
  let provider_a = services
    .native_provider(41, module_a, auth_a, &PROFILE_A)
    .expect("provider A");
  let provider_b = services
    .native_provider(42, module_b, auth_b, &PROFILE_B)
    .expect("provider B");
  assert_ne!(provider_a.identity(), provider_b.identity());
  let mut mz = [0u8; 2];
  provider_a
    .read_exact(metadata_a.base, &mut mz)
    .expect("read DOS header");
  assert_eq!(mz, [b'M', b'Z']);
  let mut header = [0u8; 16];
  provider_a
    .read_exact(metadata_a.base, &mut header)
    .expect("read signature fixture");
  let matches = provider_a
    .find_module_signature(&Signature::new(&header, &[1; 16]))
    .unwrap();
  assert_eq!(matches, vec![metadata_a.base]);
  let ambiguous = provider_a
    .find_module_signature(&Signature::new(&AMBIGUOUS_SIGNATURE_ANCHOR_A, AMBIGUOUS_SIGNATURE_MASK))
    .expect("bounded ambiguous scan");
  assert_eq!(ambiguous.len(), 2, "fixture must have exactly its two intended matches");
  assert!(ambiguous.contains(&anchor_a));
  assert!(ambiguous.contains(&anchor_b));
  let context = unsafe { NativeExecutionContext::new(&provider_a) };
  assert!(matches!(
    context.prepare_hook::<AmbiguousHookBinding>(None),
    Err(ContextError::SignatureNotFound)
  ));
}

#[test]
fn nonzero_mask_normalizes_at_provider_bridge_and_prepares_hook() {
  let services = CommonServices::new();
  let session_id = 43;
  let (metadata, module) = services.open_module_retained(session_id, "").expect("module");
  let target = exact_mask_fixture_target as *const () as usize as u64;
  assert!(target >= metadata.base && target < metadata.base + metadata.size);

  const FIXTURE_LENGTH: usize = 16;
  let mut pattern = vec![0u8; FIXTURE_LENGTH];
  let (status, transferred) = unsafe { services.read(target, pattern.as_mut_ptr(), pattern.len() as u64) };
  assert_eq!(status, AN_OK);
  assert_eq!(transferred, pattern.len() as u64);
  assert!(pattern.contains(&0), "fixture must contain a literal zero byte");
  let mask = vec![0xffu8; pattern.len()];
  let pattern: &'static [u8] = Box::leak(pattern.into_boxed_slice());
  let mask: &'static [u8] = Box::leak(mask.into_boxed_slice());
  let entry = BindingEntry::new(
    EXACT_MASK_ID,
    EXACT_MASK_ABI,
    LayoutContract::new(703, 8, 8, 8),
    BindingRoute::Direct(DirectRoute {
      module_id: 11,
      signature: Signature::new(pattern, mask),
      domain: TargetDomain::MainExecutable
    })
  );
  let entries: &'static [BindingEntry] = Box::leak(vec![entry].into_boxed_slice());
  let profile: &'static BindingProfile = Box::leak(Box::new(BindingProfile::new(703, entries)));
  let identity = unsafe {
    VerifiedNativeIdentity::from_verified_build(ModuleIdentity {
      profile_id: profile.profile_id,
      module_id: 11,
      image_base: metadata.base,
      image_size: metadata.size
    })
  };
  let provider = services
    .native_provider(session_id, module, identity, profile)
    .expect("provider");

  // The public C scan ABI remains strict; this is the pre-bridge failure that
  // the typed provider must prevent from reaching the native scanner.
  let strict_error = services
    .scan(
      session_id,
      metadata.handle,
      metadata.generation,
      0,
      metadata.size,
      pattern,
      mask,
      1
    )
    .expect_err("strict scan rejects generated nonzero mask values");
  assert_eq!(strict_error.status, AN_STATUS_INVALID_ARGUMENT);

  let signature = Signature::new(pattern, mask);
  let cold_scans = provider.test_scan_count();
  let shared = Arc::new(provider);
  let workers = (0..4)
    .map(|_| {
      let shared = Arc::clone(&shared);
      std::thread::spawn(move || shared.find_signature(&signature).expect("concurrent signature"))
    })
    .collect::<Vec<_>>();
  for worker in workers {
    assert_eq!(worker.join().expect("concurrent worker"), vec![target]);
  }
  let provider = Arc::try_unwrap(shared).ok().expect("single provider owner");
  assert_eq!(provider.test_scan_count(), cold_scans + 1);
  let mut warm_timings = Vec::new();
  for _ in 0..3 {
    let started = Instant::now();
    assert_eq!(
      provider.find_signature(&signature).expect("cached signature"),
      vec![target]
    );
    warm_timings.push(started.elapsed());
  }
  warm_timings.sort_unstable();
  let warm_median = warm_timings[warm_timings.len() / 2];
  let warm_max = warm_timings.iter().copied().max().unwrap();
  println!(
    "signature_cache_warm iterations=3 median_us={} max_us={} scans={}",
    warm_median.as_micros(),
    warm_max.as_micros(),
    provider.test_scan_count() - cold_scans
  );
  assert_eq!(provider.test_scan_count(), cold_scans + 1);

  let literal_mask = vec![1u8; pattern.len()];
  assert_eq!(
    provider
      .find_signature(&Signature::new(pattern, &literal_mask))
      .expect("normalized literal alias"),
    vec![target]
  );
  assert_eq!(
    provider
      .find_signature(&Signature::new(pattern, mask).with_follow(RelativeFollow::Auto))
      .expect("follow-mode raw cache alias"),
    vec![target]
  );
  assert_eq!(
    provider.find_signature(&Signature::new(&[], &[])),
    Err(ProviderError::ScanFailed)
  );
  assert_eq!(
    provider.find_signature(&Signature::new(pattern, &mask[..mask.len() - 1])),
    Err(ProviderError::ScanFailed)
  );
  assert_eq!(provider.test_scan_count(), cold_scans + 1);

  let mut wildcard_mask = mask.to_vec();
  wildcard_mask[0] = 0;
  assert_eq!(
    provider
      .find_signature(&Signature::new(pattern, &wildcard_mask))
      .expect("zero wildcard remains supported"),
    vec![target]
  );

  let mut mismatch = pattern.to_vec();
  mismatch[10] ^= 1;
  assert!(
    provider
      .find_signature(&Signature::new(&mismatch, mask))
      .expect("literal mismatch scan")
      .is_empty()
  );

  let context = unsafe { NativeExecutionContext::new(&provider) };
  let prepared = context
    .prepare_hook::<ExactMaskHookBinding>(None)
    .expect("exact-byte direct hook target");
  assert_eq!(prepared.revalidate(&context).expect("hook target revalidation"), target);
  assert_eq!(provider.test_scan_count(), cold_scans + 1 + 2);
  drop(prepared);

  let mut old_protection = windows::Win32::System::Memory::PAGE_EXECUTE_READ;
  assert!(
    unsafe {
      windows::Win32::System::Memory::VirtualProtect(
        target as *const _,
        pattern.len(),
        windows::Win32::System::Memory::PAGE_EXECUTE_READWRITE,
        &mut old_protection
      )
    }
    .is_ok()
  );
  unsafe {
    *(target as *mut u8).add(12) = 1;
  }
  let mut ignored_protection = windows::Win32::System::Memory::PAGE_EXECUTE_READWRITE;
  assert!(
    unsafe {
      windows::Win32::System::Memory::VirtualProtect(
        target as *const _,
        pattern.len(),
        old_protection,
        &mut ignored_protection
      )
    }
    .is_ok()
  );
  assert_eq!(provider.find_signature(&signature), Err(ProviderError::ReadFailed));
  assert_eq!(provider.test_scan_count(), cold_scans + 1 + 2);

  let mut old_protection = windows::Win32::System::Memory::PAGE_EXECUTE_READ;
  assert!(
    unsafe {
      windows::Win32::System::Memory::VirtualProtect(
        target as *const _,
        pattern.len(),
        windows::Win32::System::Memory::PAGE_EXECUTE_READWRITE,
        &mut old_protection
      )
    }
    .is_ok()
  );
  unsafe {
    *(target as *mut u8).add(12) = 0;
  }
  let mut ignored_protection = windows::Win32::System::Memory::PAGE_EXECUTE_READWRITE;
  assert!(
    unsafe {
      windows::Win32::System::Memory::VirtualProtect(
        target as *const _,
        pattern.len(),
        old_protection,
        &mut ignored_protection
      )
    }
    .is_ok()
  );
  assert_eq!(
    provider.find_signature(&signature).expect("restored cache anchor"),
    vec![target]
  );
  assert_eq!(provider.test_scan_count(), cold_scans + 1 + 2);
}

#[test]
fn static_route_cache_refreshes_relative_pointer_and_owned_data() {
  const DATA_LENGTH: usize = 8;
  let services = CommonServices::new();
  let session_id = 64;
  let (metadata, module) = services.open_module_retained(session_id, "").expect("module");
  let data_a = unsafe {
    windows::Win32::System::Memory::VirtualAlloc(
      None,
      4096,
      windows::Win32::System::Memory::MEM_COMMIT | windows::Win32::System::Memory::MEM_RESERVE,
      windows::Win32::System::Memory::PAGE_READWRITE
    )
  };
  let data_b = unsafe {
    windows::Win32::System::Memory::VirtualAlloc(
      None,
      4096,
      windows::Win32::System::Memory::MEM_COMMIT | windows::Win32::System::Memory::MEM_RESERVE,
      windows::Win32::System::Memory::PAGE_READWRITE
    )
  };
  assert!(!data_a.is_null() && !data_b.is_null(), "owned static data allocations");
  let _data_a = OwnedStaticData(data_a);
  let _data_b = OwnedStaticData(data_b);
  let data_a = data_a as u64;
  let data_b = data_b as u64;
  let anchor = core::ptr::addr_of_mut!(STATIC_ROUTE_ANCHOR) as *mut u8 as u64;
  let slot_a = core::ptr::addr_of_mut!(STATIC_ROUTE_SLOT_A) as *mut u64 as u64;
  let slot_b = core::ptr::addr_of_mut!(STATIC_ROUTE_SLOT_B) as *mut u64 as u64;
  assert!(anchor >= metadata.base && anchor < metadata.base + metadata.size);
  assert!(slot_a >= metadata.base && slot_a < metadata.base + metadata.size);
  assert!(slot_b >= metadata.base && slot_b < metadata.base + metadata.size);

  let seed = anchor ^ slot_a ^ data_a;
  let mut marker = [0u8; 8];
  for (index, byte) in marker.iter_mut().enumerate() {
    *byte = (seed.rotate_left((index * 7) as u32).to_le_bytes()[index] ^ (0x31 + index as u8)) | 1;
  }
  unsafe {
    std::ptr::copy_nonoverlapping(marker.as_ptr(), anchor as *mut u8, marker.len());
    std::ptr::write_bytes((anchor as *mut u8).add(8), 0, 8);
  }
  write_relative_slot(anchor, slot_a);
  write_pointer_slot(slot_a, data_a);
  write_pointer_slot(slot_b, data_b);
  write_owned_data(data_a, [0x10, 0x00, 0x20, 0x30, 0x00, 0x40, 0x50, 0x60]);
  write_owned_data(data_b, [0xb0, 0x00, 0xa0, 0x90, 0x00, 0x80, 0x70, 0x60]);

  let mut pattern = vec![0u8; 16];
  let (status, transferred) = unsafe { services.read(anchor, pattern.as_mut_ptr(), pattern.len() as u64) };
  assert_eq!((status, transferred), (AN_OK, pattern.len() as u64));
  let mut mask = vec![1u8; pattern.len()];
  mask[8..12].fill(0);
  let pattern: &'static [u8] = Box::leak(pattern.into_boxed_slice());
  let mask: &'static [u8] = Box::leak(mask.into_boxed_slice());
  let offsets: &'static [u16] = Box::leak(vec![8u16].into_boxed_slice());
  let entry = BindingEntry::new(
    STATIC_ROUTE_ID,
    STATIC_ROUTE_ABI,
    LayoutContract::new(704, DATA_LENGTH as u32, DATA_LENGTH as u32, DATA_LENGTH as u32),
    BindingRoute::Static(StaticRoute {
      module_id: 11,
      signature: Signature::new(pattern, mask).with_follow(RelativeFollow::Explicit { offsets }),
      indirection: StaticIndirection::Pointer,
      length: DATA_LENGTH as u64
    })
  );
  let entries: &'static [BindingEntry] = Box::leak(vec![entry].into_boxed_slice());
  let profile: &'static BindingProfile = Box::leak(Box::new(BindingProfile::new(704, entries)));
  let identity = unsafe {
    VerifiedNativeIdentity::from_verified_build(ModuleIdentity {
      profile_id: profile.profile_id,
      module_id: 11,
      image_base: metadata.base,
      image_size: metadata.size
    })
  };
  let provider = services
    .native_provider(session_id, module.clone(), identity, profile)
    .expect("static route provider");
  let module_scanner = ModuleScanFixture(&provider);
  let context = unsafe { NativeExecutionContext::new(&module_scanner) };
  let cold_scans = provider.test_scan_count();

  let cold_started = Instant::now();
  let first = context.prepare_data::<StaticRouteBinding>().expect("first static data");
  assert_eq!(first.data().address(), data_a);
  assert_eq!(
    read_owned_data(&provider, first.data().address()),
    [0x10, 0x00, 0x20, 0x30, 0x00, 0x40, 0x50, 0x60]
  );
  let cold_full_read = cold_started.elapsed();
  assert_eq!(provider.test_scan_count(), cold_scans + 1);
  drop(first);

  write_owned_data(data_a, [0x11, 0x00, 0x21, 0x31, 0x00, 0x41, 0x51, 0x61]);
  let warm_started = Instant::now();
  let changed = context
    .prepare_data::<StaticRouteBinding>()
    .expect("changed static data");
  assert_eq!(changed.data().address(), data_a);
  assert_eq!(
    read_owned_data(&provider, changed.data().address()),
    [0x11, 0x00, 0x21, 0x31, 0x00, 0x41, 0x51, 0x61]
  );
  let warm_full_read = warm_started.elapsed();
  println!(
    "static_route_full_read cold_us={} warm_us={} cold_scans=1 warm_scans=1",
    cold_full_read.as_micros(),
    warm_full_read.as_micros()
  );
  assert_eq!(provider.test_scan_count(), cold_scans + 1);
  drop(changed);

  write_relative_slot(anchor, slot_b);
  let relocated = context
    .prepare_data::<StaticRouteBinding>()
    .expect("relocated relative slot");
  assert_eq!(relocated.data().address(), data_b);
  assert_eq!(
    read_owned_data(&provider, relocated.data().address()),
    [0xb0, 0x00, 0xa0, 0x90, 0x00, 0x80, 0x70, 0x60]
  );
  assert_eq!(provider.test_scan_count(), cold_scans + 1);
  drop(relocated);

  let mut old_protection = windows::Win32::System::Memory::PAGE_READWRITE;
  assert!(
    unsafe {
      windows::Win32::System::Memory::VirtualProtect(
        data_b as *const _,
        DATA_LENGTH,
        windows::Win32::System::Memory::PAGE_NOACCESS,
        &mut old_protection
      )
    }
    .is_ok()
  );
  assert!(matches!(
    context.prepare_data::<StaticRouteBinding>(),
    Err(ContextError::NotReadable)
  ));
  assert_eq!(provider.test_scan_count(), cold_scans + 1);
  let mut ignored_protection = windows::Win32::System::Memory::PAGE_NOACCESS;
  assert!(
    unsafe {
      windows::Win32::System::Memory::VirtualProtect(
        data_b as *const _,
        DATA_LENGTH,
        old_protection,
        &mut ignored_protection
      )
    }
    .is_ok()
  );
  let restored = context
    .prepare_data::<StaticRouteBinding>()
    .expect("restored readable data");
  assert_eq!(restored.data().address(), data_b);
  assert_eq!(
    read_owned_data(&provider, restored.data().address()),
    [0xb0, 0x00, 0xa0, 0x90, 0x00, 0x80, 0x70, 0x60]
  );
  assert_eq!(provider.test_scan_count(), cold_scans + 1);
  drop(restored);

  let boundary_base = core::ptr::addr_of_mut!(STATIC_ROUTE_BOUNDARY) as *mut u8 as u64;
  let boundary = boundary_base + 4095;
  assert!(boundary >= metadata.base && boundary + 16 <= metadata.base + metadata.size);
  let boundary_seed = boundary ^ slot_b ^ data_b;
  let mut boundary_bytes = [0u8; 16];
  for (index, byte) in boundary_bytes.iter_mut().enumerate() {
    *byte = (boundary_seed.rotate_left((index * 5) as u32).to_le_bytes()[index % 8] ^ (0x57 + index as u8)) | 1;
  }
  unsafe {
    std::ptr::copy_nonoverlapping(boundary_bytes.as_ptr(), boundary as *mut u8, boundary_bytes.len());
  }
  let mut boundary_pattern = vec![0u8; boundary_bytes.len()];
  let (status, transferred) =
    unsafe { services.read(boundary, boundary_pattern.as_mut_ptr(), boundary_pattern.len() as u64) };
  assert_eq!((status, transferred), (AN_OK, boundary_pattern.len() as u64));
  let boundary_pattern: &'static [u8] = Box::leak(boundary_pattern.into_boxed_slice());
  let boundary_mask: &'static [u8] = Box::leak(vec![1u8; boundary_pattern.len()].into_boxed_slice());
  let boundary_entry = BindingEntry::new(
    BOUNDARY_ID,
    STATIC_ROUTE_ABI,
    LayoutContract::new(705, 1, 1, 1),
    BindingRoute::Static(StaticRoute {
      module_id: 11,
      signature: Signature::new(boundary_pattern, boundary_mask),
      indirection: StaticIndirection::Address,
      length: 1
    })
  );
  let boundary_entries: &'static [BindingEntry] = Box::leak(vec![boundary_entry].into_boxed_slice());
  let boundary_profile: &'static BindingProfile = Box::leak(Box::new(BindingProfile::new(705, boundary_entries)));
  let boundary_identity = unsafe {
    VerifiedNativeIdentity::from_verified_build(ModuleIdentity {
      profile_id: boundary_profile.profile_id,
      module_id: 11,
      image_base: metadata.base,
      image_size: metadata.size
    })
  };
  let boundary_provider = services
    .native_provider(session_id, module.clone(), boundary_identity, boundary_profile)
    .expect("boundary provider");
  let second_page = (boundary & !4095) + 4096;
  let mut old_boundary_protection = windows::Win32::System::Memory::PAGE_READWRITE;
  assert!(
    unsafe {
      windows::Win32::System::Memory::VirtualProtect(
        second_page as *const _,
        4096,
        windows::Win32::System::Memory::PAGE_READONLY,
        &mut old_boundary_protection
      )
    }
    .is_ok()
  );
  let boundary_cold_scans = boundary_provider.test_scan_count();
  assert_eq!(
    boundary_provider
      .find_module_signature(&Signature::new(boundary_pattern, boundary_mask))
      .unwrap(),
    vec![boundary]
  );
  assert_eq!(boundary_provider.test_scan_count(), boundary_cold_scans + 1);
  assert_eq!(
    boundary_provider
      .find_module_signature(&Signature::new(boundary_pattern, boundary_mask))
      .unwrap(),
    vec![boundary]
  );
  assert_eq!(boundary_provider.test_scan_count(), boundary_cold_scans + 1);

  let mut noaccess_previous = windows::Win32::System::Memory::PAGE_READONLY;
  assert!(
    unsafe {
      windows::Win32::System::Memory::VirtualProtect(
        second_page as *const _,
        4096,
        windows::Win32::System::Memory::PAGE_NOACCESS,
        &mut noaccess_previous
      )
    }
    .is_ok()
  );
  assert_eq!(
    boundary_provider.find_module_signature(&Signature::new(boundary_pattern, boundary_mask)),
    Err(ProviderError::ReadFailed)
  );
  assert_eq!(boundary_provider.test_scan_count(), boundary_cold_scans + 1);
  let mut ignored_boundary_protection = windows::Win32::System::Memory::PAGE_NOACCESS;
  assert!(
    unsafe {
      windows::Win32::System::Memory::VirtualProtect(
        second_page as *const _,
        4096,
        noaccess_previous,
        &mut ignored_boundary_protection
      )
    }
    .is_ok()
  );
  assert_eq!(
    boundary_provider
      .find_module_signature(&Signature::new(boundary_pattern, boundary_mask))
      .unwrap(),
    vec![boundary]
  );
  assert_eq!(boundary_provider.test_scan_count(), boundary_cold_scans + 1);

  let (metadata2, module2) = services
    .open_module_retained(session_id, "")
    .expect("second generation module");
  let identity2 = unsafe {
    VerifiedNativeIdentity::from_verified_build(ModuleIdentity {
      profile_id: profile.profile_id,
      module_id: 11,
      image_base: metadata2.base,
      image_size: metadata2.size
    })
  };
  let provider2 = services
    .native_provider(session_id, module2, identity2, profile)
    .expect("second provider");
  let module_scanner2 = ModuleScanFixture(&provider2);
  let context2 = unsafe { NativeExecutionContext::new(&module_scanner2) };
  let second = context2
    .prepare_data::<StaticRouteBinding>()
    .expect("second provider cold lookup");
  assert_eq!(second.data().address(), data_b);
  assert_eq!(provider2.test_scan_count(), 1);
  assert_eq!(provider.test_scan_count(), cold_scans + 1);
}

#[test]
fn revocation_closes_new_admission_but_keeps_existing_guard() {
  let services = CommonServices::new();
  let (metadata, module) = services.open_module_retained(51, "").expect("module");
  let handle = module.handle();
  let identity = unsafe {
    VerifiedNativeIdentity::from_verified_build(ModuleIdentity {
      profile_id: PROFILE_A.profile_id,
      module_id: 11,
      image_base: metadata.base,
      image_size: metadata.size
    })
  };
  let provider = services
    .native_provider(51, module, identity, &PROFILE_A)
    .expect("provider");
  let guard = provider.admit().expect("admitted before revoke");
  assert_eq!(provider.admission().active(), 1);
  let signature = Signature::new(&AMBIGUOUS_SIGNATURE_ANCHOR_A, AMBIGUOUS_SIGNATURE_MASK);
  assert!(provider.find_signature(&signature).is_ok());
  assert_eq!(services.close_module(51, metadata.handle, metadata.generation), AN_OK);
  let close_guard = provider.admit().expect("close does not close provider gate");
  assert_eq!(provider.find_signature(&signature), Err(ProviderError::Unavailable));
  drop(close_guard);
  services.revoke_session(51);
  assert!(provider.admit().is_err());
  assert_eq!(provider.find_signature(&signature), Err(ProviderError::Unavailable));
  assert_eq!(provider.admission().active(), 1);
  drop(provider);
  assert!(super::modules::module_path(windows::Win32::Foundation::HMODULE(handle as *mut std::ffi::c_void)).is_some());
  drop(guard);
}

#[derive(Default)]
struct FixtureBackend {
  disabled: AtomicUsize,
  removed: AtomicUsize
}

impl HookBackend for FixtureBackend {
  type Trampoline = DropCounter;
  type Error = &'static str;

  fn disable(&self, _target: u64) -> Result<(), Self::Error> {
    self.disabled.fetch_add(1, Ordering::SeqCst);
    Ok(())
  }

  unsafe fn entry_quiescence(&self, _target: u64) -> Option<andromeda_native::lifecycle::EntryQuiescenceToken> {
    Some(unsafe { andromeda_native::lifecycle::EntryQuiescenceToken::from_backend_proof() })
  }

  fn remove(&self, _target: u64) -> Result<(), Self::Error> {
    self.removed.fetch_add(1, Ordering::SeqCst);
    Ok(())
  }
}

struct DropCounter(Arc<AtomicUsize>);

impl Drop for DropCounter {
  fn drop(&mut self) {
    self.0.fetch_add(1, Ordering::SeqCst);
  }
}

struct FailingBackend;

impl HookBackend for FailingBackend {
  type Trampoline = ();
  type Error = ();

  fn disable(&self, _target: u64) -> Result<(), Self::Error> {
    Err(())
  }

  fn remove(&self, _target: u64) -> Result<(), Self::Error> {
    Ok(())
  }
}

struct RemoveFailBackend;

impl HookBackend for RemoveFailBackend {
  type Trampoline = ();
  type Error = ();

  fn disable(&self, _target: u64) -> Result<(), Self::Error> {
    Ok(())
  }

  unsafe fn entry_quiescence(&self, _target: u64) -> Option<andromeda_native::lifecycle::EntryQuiescenceToken> {
    Some(unsafe { andromeda_native::lifecycle::EntryQuiescenceToken::from_backend_proof() })
  }

  fn remove(&self, _target: u64) -> Result<(), Self::Error> {
    Err(())
  }
}

#[test]
fn hook_teardown_closes_admission_before_backend_and_drops_after_invocation() {
  let services = CommonServices::new();
  let (_, module) = services.open_module_retained(61, "").expect("module");
  let dropped = Arc::new(AtomicUsize::new(0));
  let backend = Arc::new(FixtureBackend::default());
  let hook = RetainedHook::new(Arc::clone(&backend), 0x1000, DropCounter(Arc::clone(&dropped)), module);
  assert_eq!(hook.teardown(), TeardownResult::Quiescent);
  assert_eq!(backend.removed.load(Ordering::SeqCst), 1);
  assert_eq!(backend.disabled.load(Ordering::SeqCst), 1);
  assert_eq!(dropped.load(Ordering::SeqCst), 0);
  assert!(hook.admit().is_err());
  drop(hook);
  assert_eq!(dropped.load(Ordering::SeqCst), 1);
}

#[test]
fn failed_backend_remains_resident_and_rejects_replacement_admission() {
  let services = CommonServices::new();
  let (_, module) = services.open_module_retained(62, "").expect("module");
  let hook = RetainedHook::new(Arc::new(FailingBackend), 0x2000, (), module);
  assert_eq!(hook.teardown(), TeardownResult::FailedResident);
  assert!(hook.admit().is_err());
  assert_eq!(hook.teardown(), TeardownResult::FailedResident);
}

#[test]
fn remove_error_remains_resident_and_teardown_from_callback_is_bounded() {
  let services = CommonServices::new();
  let (_, module) = services.open_module_retained(63, "").expect("module");
  let hook = RetainedHook::new(Arc::new(RemoveFailBackend), 0x3000, (), module.clone());
  let invocation = hook.admit().expect("admitted callback");
  assert_eq!(hook.teardown(), TeardownResult::FailedResident);
  drop(invocation);
  assert!(hook.admit().is_err());

  let remove_error_hook = RetainedHook::new(Arc::new(RemoveFailBackend), 0x3001, (), module);
  assert_eq!(remove_error_hook.teardown(), TeardownResult::FailedResident);
  assert!(remove_error_hook.admit().is_err());
}

struct BackendDropCounter(Arc<AtomicUsize>);

impl Drop for BackendDropCounter {
  fn drop(&mut self) {
    self.0.fetch_add(1, Ordering::SeqCst);
  }
}

impl HookBackend for BackendDropCounter {
  type Trampoline = ();
  type Error = ();

  fn disable(&self, _target: u64) -> Result<(), Self::Error> {
    Ok(())
  }

  fn remove(&self, _target: u64) -> Result<(), Self::Error> {
    Ok(())
  }
}

#[test]
fn live_hook_drop_retains_backend_and_invocation_module_owner() {
  let services = CommonServices::new();
  let (_, module) = services.open_module_retained(64, "").expect("module");
  let drops = Arc::new(AtomicUsize::new(0));
  let hook = RetainedHook::new(Arc::new(BackendDropCounter(Arc::clone(&drops))), 0x4000, (), module);
  let invocation = hook.admit().expect("invocation");
  drop(hook);
  assert_eq!(drops.load(Ordering::SeqCst), 0);
  drop(invocation);
  assert_eq!(drops.load(Ordering::SeqCst), 0);
}

#[test]
fn minhook_backend_is_a_shared_typed_disable_remove_adapter() {
  let _backend: MinHookBackend<unsafe extern "system" fn()> = MinHookBackend::new();
}
