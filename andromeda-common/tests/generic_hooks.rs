#![cfg(all(target_arch = "x86_64", target_os = "windows"))]

use andromeda_common::services::{
  CreateError, HookAccess, HookBackend, HookCreationBackend, HookFn, HookGroup, InstallError, InstalledHook,
  MinHookBackend, NativeServicesProvider, VerifiedNativeIdentity, install
};
use andromeda_native::support::{
  AbiContract, Binding, BindingEntry, BindingId, BindingKind, BindingProfile, BindingRoute, BindingSpec,
  CallingConvention, DirectRoute, HiddenReturn, LayoutContract, ModuleIdentity, NativeExecutionContext,
  ReceiverPlacement, RelativeFollow, Signature, TargetDomain, ValueCarrier, VirtualRoute
};
use andromeda_native::{GameId, GenericBuildFingerprint, GenericBuildProfile, TargetIdentity, select_profile};
use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, Once, OnceLock};

type DirectFn = unsafe extern "win64" fn(u32) -> u32;
type VirtualFn = unsafe extern "win64" fn(*mut c_void, u32) -> u32;

const MODULE_A: u64 = 0x51_41;
const MODULE_B: u64 = 0x51_42;
const PROFILE_A: u64 = 0x61_41;
const PROFILE_B: u64 = 0x61_42;
const BAD_ABI_PROFILE: u64 = 0x62_01;
const BAD_SCHEMA_PROFILE: u64 = 0x62_02;
const MISSING_PROFILE: u64 = 0x62_03;

const DIRECT_ABI: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
);
const VIRTUAL_ABI: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
);
const LAYOUT: LayoutContract = LayoutContract::new(0x71_01, 8, 8, 8);
const WRONG_LAYOUT: LayoutContract = LayoutContract::new(0x71_02, 8, 8, 8);
const WRONG_ABI: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64)],
  ValueCarrier::Integer(32)
);
const DIRECT_ID: BindingId = BindingId::new("fixture.alpha", "Direct", "invoke", "(u32) -> u32");
const VIRTUAL_ID: BindingId = BindingId::new("fixture.alpha", "Virtual", "invoke", "(u32) -> u32");
const OTHER_ID: BindingId = BindingId::new("fixture.other", "Direct", "invoke", "(u32) -> u32");
const DIRECT_SPEC: BindingSpec = BindingSpec::new(DIRECT_ID, BindingKind::Direct, DIRECT_ABI, LAYOUT);
const VIRTUAL_SPEC: BindingSpec = BindingSpec::new(VIRTUAL_ID, BindingKind::Virtual, VIRTUAL_ABI, LAYOUT);
const OTHER_SPEC: BindingSpec = BindingSpec::new(OTHER_ID, BindingKind::Direct, DIRECT_ABI, LAYOUT);

const DIRECT_A_BYTES: [u8; 21] = [
  0xa7, 0x14, 0x61, 0x92, 0x2b, 0x4c, 0x83, 0xd5, 0xe6, 0x17, 0x38, 0x49, 0x5a, 0x6b, 0x7c, 0x8d, 0xe9, 0, 0, 0, 0
];
const DIRECT_B_BYTES: [u8; 21] = [
  0xb8, 0x25, 0x72, 0xa3, 0x3c, 0x5d, 0x94, 0xe6, 0xf7, 0x28, 0x49, 0x5a, 0x6b, 0x7c, 0x8d, 0x9e, 0xe9, 0, 0, 0, 0
];
const DIRECT_MASK: [u8; 21] = [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0];
const DIRECT_FOLLOW: &[u16] = &[17];

struct DirectBinding;
impl Binding for DirectBinding {
  const SPEC: BindingSpec = DIRECT_SPEC;
}

struct VirtualBinding;
impl Binding for VirtualBinding {
  const SPEC: BindingSpec = VIRTUAL_SPEC;
}

struct OtherBinding;
impl Binding for OtherBinding {
  const SPEC: BindingSpec = OTHER_SPEC;
}

const fn direct_entry(
  module_id: u64,
  bytes: &'static [u8; 21],
  abi: AbiContract,
  layout: LayoutContract
) -> BindingEntry {
  BindingEntry::new(
    DIRECT_ID,
    abi,
    layout,
    BindingRoute::Direct(DirectRoute {
      module_id,
      signature: Signature::new(bytes, &DIRECT_MASK).with_follow(RelativeFollow::Explicit { offsets: DIRECT_FOLLOW }),
      domain: TargetDomain::MainExecutable
    })
  )
}

const fn virtual_entry(module_id: u64, slot: u32) -> BindingEntry {
  BindingEntry::new(
    VIRTUAL_ID,
    VIRTUAL_ABI,
    LAYOUT,
    BindingRoute::Virtual(VirtualRoute {
      module_id,
      slot,
      receiver_adjustment: 0,
      domain: TargetDomain::MainExecutable
    })
  )
}

static GOOD_ENTRIES_A: &[BindingEntry] = &[
  direct_entry(MODULE_A, &DIRECT_A_BYTES, DIRECT_ABI, LAYOUT),
  virtual_entry(MODULE_A, 0)
];
static GOOD_ENTRIES_B: &[BindingEntry] = &[
  direct_entry(MODULE_B, &DIRECT_B_BYTES, DIRECT_ABI, LAYOUT),
  virtual_entry(MODULE_B, 2)
];
static GOOD_BINDINGS_A: BindingProfile = BindingProfile::new(PROFILE_A, GOOD_ENTRIES_A);
static GOOD_BINDINGS_B: BindingProfile = BindingProfile::new(PROFILE_B, GOOD_ENTRIES_B);
static BAD_ABI_ENTRIES: &[BindingEntry] = &[
  direct_entry(MODULE_A, &DIRECT_A_BYTES, WRONG_ABI, LAYOUT),
  virtual_entry(MODULE_A, 0)
];
static BAD_SCHEMA_ENTRIES: &[BindingEntry] = &[
  direct_entry(MODULE_A, &DIRECT_A_BYTES, DIRECT_ABI, WRONG_LAYOUT),
  virtual_entry(MODULE_A, 0)
];
static MISSING_ENTRIES: &[BindingEntry] = &[virtual_entry(MODULE_A, 0)];
static BAD_ABI_BINDINGS: BindingProfile = BindingProfile::new(BAD_ABI_PROFILE, BAD_ABI_ENTRIES);
static BAD_SCHEMA_BINDINGS: BindingProfile = BindingProfile::new(BAD_SCHEMA_PROFILE, BAD_SCHEMA_ENTRIES);
static MISSING_BINDINGS: BindingProfile = BindingProfile::new(MISSING_PROFILE, MISSING_ENTRIES);

struct CountingMinHookBackend<F: HookFn> {
  inner: MinHookBackend<F>,
  create: AtomicUsize,
  enable: AtomicUsize,
  disable: AtomicUsize,
  remove: AtomicUsize
}

impl<F: HookFn> CountingMinHookBackend<F> {
  fn new() -> Self {
    Self {
      inner: MinHookBackend::new(),
      create: AtomicUsize::new(0),
      enable: AtomicUsize::new(0),
      disable: AtomicUsize::new(0),
      remove: AtomicUsize::new(0)
    }
  }
}

impl<F: HookFn> HookBackend for CountingMinHookBackend<F> {
  type Trampoline = F;
  type Error = min_hook_rs::HookError;

  fn disable(&self, target: u64) -> Result<(), Self::Error> {
    self.disable.fetch_add(1, Ordering::SeqCst);
    self.inner.disable(target)
  }

  fn remove(&self, target: u64) -> Result<(), Self::Error> {
    self.remove.fetch_add(1, Ordering::SeqCst);
    self.inner.remove(target)
  }
}

impl<F: HookFn> HookCreationBackend<F> for CountingMinHookBackend<F> {
  unsafe fn create_disabled(&self, target: u64, detour: F) -> Result<F, CreateError<Self::Error>> {
    self.create.fetch_add(1, Ordering::SeqCst);
    unsafe { self.inner.create_disabled(target, detour) }
  }

  fn enable(&self, target: u64) -> Result<(), Self::Error> {
    self.enable.fetch_add(1, Ordering::SeqCst);
    if std::env::var_os("GENERIC_HOOK_TEST_SKIP_ENABLE").is_some() {
      return Ok(());
    }
    self.inner.enable(target)
  }
}

static MINHOOK_INIT: Once = Once::new();
static DIRECT_ACCESS_A: OnceLock<Mutex<Option<HookAccess<DirectFn>>>> = OnceLock::new();
static DIRECT_ACCESS_B: OnceLock<Mutex<Option<HookAccess<DirectFn>>>> = OnceLock::new();
static VIRTUAL_ACCESS_A: OnceLock<Mutex<Option<HookAccess<VirtualFn>>>> = OnceLock::new();
static VIRTUAL_ACCESS_B: OnceLock<Mutex<Option<HookAccess<VirtualFn>>>> = OnceLock::new();
static DIRECT_POLICY_A: AtomicUsize = AtomicUsize::new(0);
static DIRECT_POLICY_B: AtomicUsize = AtomicUsize::new(0);
static VIRTUAL_POLICY_A: AtomicUsize = AtomicUsize::new(0);
static VIRTUAL_POLICY_B: AtomicUsize = AtomicUsize::new(0);

fn initialize_minhook() {
  MINHOOK_INIT.call_once(|| min_hook_rs::initialize().expect("MinHook initialize"));
}

fn set_access<F: HookFn>(slot: &OnceLock<Mutex<Option<HookAccess<F>>>>, access: HookAccess<F>) {
  *slot.get_or_init(|| Mutex::new(None)).lock().expect("hook access slot") = Some(access);
}

fn current_access<F: HookFn>(slot: &OnceLock<Mutex<Option<HookAccess<F>>>>) -> Option<HookAccess<F>> {
  slot
    .get()
    .and_then(|value| value.lock().ok().and_then(|access| access.clone()))
}

fn direct_dispatch(
  slot: &OnceLock<Mutex<Option<HookAccess<DirectFn>>>>,
  policy: &AtomicUsize,
  value: u32,
  delta: u32
) -> u32 {
  let Some(access) = current_access(slot) else { return 0 };
  let Some(lease) = access.enter() else { return 0 };
  let result = unsafe { (lease.original())(value) };
  if lease.policy_allowed() {
    policy.fetch_add(1, Ordering::SeqCst);
    result + delta
  } else {
    result
  }
}

fn virtual_dispatch(
  slot: &OnceLock<Mutex<Option<HookAccess<VirtualFn>>>>,
  policy: &AtomicUsize,
  object: *mut c_void,
  value: u32,
  delta: u32
) -> u32 {
  let Some(access) = current_access(slot) else { return 0 };
  let Some(lease) = access.enter() else { return 0 };
  let result = unsafe { (lease.original())(object, value) };
  if lease.policy_allowed() {
    policy.fetch_add(1, Ordering::SeqCst);
    result + delta
  } else {
    result
  }
}

unsafe extern "win64" fn direct_detour_a(value: u32) -> u32 {
  direct_dispatch(&DIRECT_ACCESS_A, &DIRECT_POLICY_A, value, 111)
}
unsafe extern "win64" fn direct_detour_b(value: u32) -> u32 {
  direct_dispatch(&DIRECT_ACCESS_B, &DIRECT_POLICY_B, value, 222)
}
unsafe extern "win64" fn virtual_detour_a(object: *mut c_void, value: u32) -> u32 {
  virtual_dispatch(&VIRTUAL_ACCESS_A, &VIRTUAL_POLICY_A, object, value, 333)
}
unsafe extern "win64" fn virtual_detour_b(object: *mut c_void, value: u32) -> u32 {
  virtual_dispatch(&VIRTUAL_ACCESS_B, &VIRTUAL_POLICY_B, object, value, 444)
}

unsafe extern "system" {
  fn LoadLibraryW(name: *const u16) -> *mut c_void;
  fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
}

unsafe fn load_fixture(path: &str) -> *mut c_void {
  let wide = path.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
  let module = unsafe { LoadLibraryW(wide.as_ptr()) };
  assert!(!module.is_null(), "LoadLibraryW failed for {path}");
  module
}

unsafe fn export<T: Copy>(module: *mut c_void, name: &'static [u8]) -> T {
  let address = unsafe { GetProcAddress(module, name.as_ptr()) };
  assert!(!address.is_null(), "missing fixture export");
  unsafe { std::mem::transmute_copy(&address) }
}

fn provider_for(
  services: &andromeda_common::services::CommonServices,
  session: u64,
  module: andromeda_common::services::RetainedModuleHandle,
  metadata: andromeda_abi::AnModuleV1,
  profile_id: u64,
  module_id: u64,
  bindings: &'static BindingProfile
) -> Arc<NativeServicesProvider<'static>> {
  let identity = ModuleIdentity {
    profile_id,
    module_id,
    image_base: metadata.base,
    image_size: metadata.size
  };
  let capability = unsafe { VerifiedNativeIdentity::from_verified_build(identity) };
  Arc::new(
    services
      .native_provider(session, module, capability, bindings)
      .expect("native provider")
  )
}

fn install_direct<C, P>(
  group: &HookGroup,
  prepared: &andromeda_native::support::PreparedHook,
  context: &NativeExecutionContext<'_, P>,
  module: andromeda_common::services::RetainedModuleHandle,
  backend: Arc<C>,
  owner: Arc<NativeServicesProvider<'static>>,
  detour: DirectFn,
  slot: &'static OnceLock<Mutex<Option<HookAccess<DirectFn>>>>
) -> Result<InstalledHook<DirectFn>, InstallError<min_hook_rs::HookError, andromeda_common::services::PublishError>>
where
  C: HookCreationBackend<DirectFn, Error = min_hook_rs::HookError>,
  P: andromeda_native::support::NativeProvider
{
  unsafe {
    install::<C, DirectFn, P, NativeServicesProvider<'static>, (), DirectBinding>(
      group,
      prepared,
      context,
      module,
      backend,
      owner,
      detour,
      move |access| {
        set_access(slot, access);
        Arc::new(())
      },
      |_| Ok(())
    )
  }
}

fn install_virtual<C, P>(
  group: &HookGroup,
  prepared: &andromeda_native::support::PreparedHook,
  context: &NativeExecutionContext<'_, P>,
  module: andromeda_common::services::RetainedModuleHandle,
  backend: Arc<C>,
  owner: Arc<NativeServicesProvider<'static>>,
  detour: VirtualFn,
  slot: &'static OnceLock<Mutex<Option<HookAccess<VirtualFn>>>>
) -> Result<InstalledHook<VirtualFn>, InstallError<min_hook_rs::HookError, andromeda_common::services::PublishError>>
where
  C: HookCreationBackend<VirtualFn, Error = min_hook_rs::HookError>,
  P: andromeda_native::support::NativeProvider
{
  unsafe {
    install::<C, VirtualFn, P, NativeServicesProvider<'static>, (), VirtualBinding>(
      group,
      prepared,
      context,
      module,
      backend,
      owner,
      detour,
      move |access| {
        set_access(slot, access);
        Arc::new(())
      },
      |_| Ok(())
    )
  }
}

fn run_build(
  build: u32,
  fixture: *mut c_void,
  services: &andromeda_common::services::CommonServices,
  module: andromeda_common::services::RetainedModuleHandle,
  metadata: andromeda_abi::AnModuleV1,
  selected: &'static GenericBuildProfile,
  module_id: u64,
  profile_id: u64,
  direct_detour: DirectFn,
  virtual_detour: VirtualFn,
  direct_slot: &'static OnceLock<Mutex<Option<HookAccess<DirectFn>>>>,
  virtual_slot: &'static OnceLock<Mutex<Option<HookAccess<VirtualFn>>>>,
  direct_policy: &'static AtomicUsize,
  virtual_policy: &'static AtomicUsize,
  direct_delta: u32,
  virtual_delta: u32
) {
  let reset = unsafe { export::<unsafe extern "system" fn()>(fixture, b"fixture_reset\0") };
  let invoke_direct = unsafe { export::<unsafe extern "system" fn(u32) -> u32>(fixture, b"fixture_invoke_direct\0") };
  let create_object =
    unsafe { export::<unsafe extern "system" fn(u32) -> *mut c_void>(fixture, b"fixture_create_object\0") };
  let invoke_virtual =
    unsafe { export::<unsafe extern "system" fn(*mut c_void, u32) -> u32>(fixture, b"fixture_invoke_virtual\0") };
  let free_object = unsafe { export::<unsafe extern "system" fn(*mut c_void)>(fixture, b"fixture_free_object\0") };
  let direct_counter = unsafe { export::<unsafe extern "system" fn() -> u32>(fixture, b"fixture_direct_counter\0") };
  let virtual_counter = unsafe { export::<unsafe extern "system" fn() -> u32>(fixture, b"fixture_virtual_counter\0") };
  unsafe { reset() };
  direct_policy.store(0, Ordering::SeqCst);
  virtual_policy.store(0, Ordering::SeqCst);

  let object = unsafe { create_object(5) };
  assert!(!object.is_null(), "fixture object allocation");
  let provider = provider_for(
    services,
    0x7000 + u64::from(build),
    module.clone(),
    metadata,
    profile_id,
    module_id,
    selected.bindings
  );
  let provider_weak = Arc::downgrade(&provider);
  let group = HookGroup::new().expect("hook group");
  let (direct_hook, virtual_hook) = {
    let context = unsafe { NativeExecutionContext::new(provider.as_ref()) };
    let direct_prepared = context.prepare_hook::<DirectBinding>(None).expect("direct target");
    let virtual_prepared = context
      .prepare_hook::<VirtualBinding>(Some(object as u64))
      .expect("virtual target");
    let direct_backend = Arc::new(CountingMinHookBackend::<DirectFn>::new());
    let virtual_backend = Arc::new(CountingMinHookBackend::<VirtualFn>::new());
    let direct_hook = install_direct(
      &group,
      &direct_prepared,
      &context,
      module.clone(),
      direct_backend.clone(),
      provider.clone(),
      direct_detour,
      direct_slot
    )
    .expect("MinHook direct installation");
    let virtual_hook = install_virtual(
      &group,
      &virtual_prepared,
      &context,
      module.clone(),
      virtual_backend.clone(),
      provider.clone(),
      virtual_detour,
      virtual_slot
    )
    .expect("MinHook virtual installation");
    assert_eq!(direct_backend.create.load(Ordering::SeqCst), 1);
    assert_eq!(direct_backend.enable.load(Ordering::SeqCst), 1);
    assert_eq!(virtual_backend.create.load(Ordering::SeqCst), 1);
    assert_eq!(virtual_backend.enable.load(Ordering::SeqCst), 1);
    (direct_hook, virtual_hook)
  };

  let direct_first = unsafe { invoke_direct(7) };
  let virtual_first = unsafe { invoke_virtual(object, 9) };
  assert_eq!(direct_first, 10000 * build + 7 + 1 + direct_delta);
  assert_eq!(virtual_first, 30000 + 10000 * (build - 1) + 9 + 5 + 1 + virtual_delta);
  assert_eq!(unsafe { direct_counter() }, 1);
  assert_eq!(unsafe { virtual_counter() }, 1);
  assert_eq!(direct_policy.load(Ordering::SeqCst), 1);
  assert_eq!(virtual_policy.load(Ordering::SeqCst), 1);

  group.cancel();
  let direct_cancelled = unsafe { invoke_direct(7) };
  let virtual_cancelled = unsafe { invoke_virtual(object, 9) };
  assert_eq!(direct_cancelled, 10000 * build + 7 + 2);
  assert_eq!(virtual_cancelled, 30000 + 10000 * (build - 1) + 9 + 5 + 2);
  assert_eq!(direct_policy.load(Ordering::SeqCst), 1);
  assert_eq!(virtual_policy.load(Ordering::SeqCst), 1);

  drop(provider);
  drop(module);
  assert!(
    provider_weak.upgrade().is_some(),
    "installed hook retains provider after caller drop"
  );
  assert_eq!(direct_hook.teardown(), andromeda_native::TeardownResult::FailedResident);
  assert_eq!(
    virtual_hook.teardown(),
    andromeda_native::TeardownResult::FailedResident
  );
  let direct_after_teardown = unsafe { invoke_direct(7) };
  let virtual_after_teardown = unsafe { invoke_virtual(object, 9) };
  assert_eq!(direct_after_teardown, 10000 * build + 7 + 3);
  assert_eq!(virtual_after_teardown, 30000 + 10000 * (build - 1) + 9 + 5 + 3);
  assert_eq!(direct_policy.load(Ordering::SeqCst), 1);
  assert_eq!(virtual_policy.load(Ordering::SeqCst), 1);
  assert_eq!(unsafe { direct_counter() }, 3);
  assert_eq!(unsafe { virtual_counter() }, 3);

  let replacement_provider = provider_for(
    services,
    0xA000 + u64::from(build),
    services
      .open_module_retained(
        0xA000 + u64::from(build),
        if build == 1 { "native-hook-1.dll" } else { "native-hook-2.dll" }
      )
      .expect("replacement module")
      .1,
    metadata,
    profile_id,
    module_id,
    selected.bindings
  );
  let replacement_context = unsafe { NativeExecutionContext::new(replacement_provider.as_ref()) };
  let replacement_prepared = replacement_context
    .prepare_hook::<DirectBinding>(None)
    .expect("replacement target");
  let replacement_backend = Arc::new(CountingMinHookBackend::<DirectFn>::new());
  let replacement_group = HookGroup::new().expect("replacement group");
  let replacement = install_direct(
    &replacement_group,
    &replacement_prepared,
    &replacement_context,
    replacement_provider.module().clone(),
    replacement_backend.clone(),
    replacement_provider.clone(),
    direct_detour,
    direct_slot
  );
  assert!(matches!(replacement, Err(InstallError::TargetConflict)));
  assert_eq!(replacement_backend.create.load(Ordering::SeqCst), 0);
  replacement_group.cancel();
  unsafe { free_object(object) };
}

#[test]
#[ignore = "requires the independent native MinHook fixture pair and Wine"]
fn two_dll_min_hook_native_execution() {
  initialize_minhook();
  let directory = std::env::var("GENERIC_HOOK_FIXTURE_DIR").expect("GENERIC_HOOK_FIXTURE_DIR");
  let mut loaders = Vec::new();
  for build in [1u32, 2u32] {
    let path = format!(r"{directory}\native-hook-{build}.dll");
    loaders.push(unsafe { load_fixture(&path) });
  }
  let services = andromeda_common::services::CommonServices::new();
  let (metadata_a, module_a) = services
    .open_module_retained(0x7001, "native-hook-1.dll")
    .expect("fixture A lease");
  let (metadata_b, module_b) = services
    .open_module_retained(0x7002, "native-hook-2.dll")
    .expect("fixture B lease");
  assert_ne!(
    metadata_a.sha256, metadata_b.sha256,
    "loaded fixture SHA fingerprints must differ"
  );

  let profiles: &'static [GenericBuildProfile] = Box::leak(Box::new([
    GenericBuildProfile {
      fingerprint: GenericBuildFingerprint {
        game_id: GameId::new("game.alpha").unwrap(),
        target: TargetIdentity::new("native-hook-1.dll", "x86_64-windows"),
        digest: metadata_a.sha256
      },
      opaque_version: Some(String::from("alpha-v1")),
      bindings: &GOOD_BINDINGS_A
    },
    GenericBuildProfile {
      fingerprint: GenericBuildFingerprint {
        game_id: GameId::new("game.alpha").unwrap(),
        target: TargetIdentity::new("native-hook-2.dll", "x86_64-windows"),
        digest: metadata_b.sha256
      },
      opaque_version: Some(String::from("alpha-v2")),
      bindings: &GOOD_BINDINGS_B
    }
  ]));
  let selected_a = select_profile(profiles, &profiles[0].fingerprint).expect("exact profile A");
  let selected_b = select_profile(profiles, &profiles[1].fingerprint).expect("exact profile B");
  assert_eq!(selected_a.opaque_version.as_deref(), Some("alpha-v1"));
  assert_eq!(selected_b.opaque_version.as_deref(), Some("alpha-v2"));
  assert!(matches!(
    select_profile(
      profiles,
      &GenericBuildFingerprint {
        game_id: GameId::new("game.alpha").unwrap(),
        target: TargetIdentity::new("native-hook-1.dll", "x86_64-windows"),
        digest: [0; 32]
      }
    ),
    Err(andromeda_native::ProfileSelectionError::UnknownBuild)
  ));
  assert!(matches!(
    select_profile(
      profiles,
      &GenericBuildFingerprint {
        game_id: GameId::new("game.beta").unwrap(),
        target: TargetIdentity::new("native-hook-2.dll", "x86_64-windows"),
        digest: metadata_b.sha256
      }
    ),
    Err(andromeda_native::ProfileSelectionError::UnknownBuild)
  ));

  // Wrong binding, generation, ABI, schema, and missing-entry paths all stop
  // before the wrapped real MinHook creation operation.
  let provider = provider_for(
    &services,
    0x7001,
    module_a.clone(),
    metadata_a,
    PROFILE_A,
    MODULE_A,
    &GOOD_BINDINGS_A
  );
  let context = unsafe { NativeExecutionContext::new(provider.as_ref()) };
  let prepared = context
    .prepare_hook::<DirectBinding>(None)
    .expect("valid prepared direct target");
  let wrong_backend = Arc::new(CountingMinHookBackend::<DirectFn>::new());
  let wrong_group = HookGroup::new().unwrap();
  let wrong_binding = unsafe {
    install::<_, DirectFn, _, _, (), OtherBinding>(
      &wrong_group,
      &prepared,
      &context,
      module_a.clone(),
      wrong_backend.clone(),
      provider.clone(),
      direct_detour_a,
      |_| Arc::new(()),
      |_| Ok(())
    )
  };
  assert!(matches!(wrong_binding, Err(InstallError::Context(_))));
  assert_eq!(wrong_backend.create.load(Ordering::SeqCst), 0);
  let (_, wrong_generation_module) = services.open_module_retained(0x7101, "native-hook-1.dll").unwrap();
  let generation_backend = Arc::new(CountingMinHookBackend::<DirectFn>::new());
  let generation_group = HookGroup::new().unwrap();
  let generation_result = unsafe {
    install::<_, DirectFn, _, _, (), DirectBinding>(
      &generation_group,
      &prepared,
      &context,
      wrong_generation_module,
      generation_backend.clone(),
      provider.clone(),
      direct_detour_a,
      |_| Arc::new(()),
      |_| Ok(())
    )
  };
  assert!(matches!(generation_result, Err(InstallError::ModuleMismatch)));
  assert_eq!(generation_backend.create.load(Ordering::SeqCst), 0);
  wrong_group.cancel();
  generation_group.cancel();
  drop(context);
  drop(prepared);
  drop(provider);

  for (session, bindings, profile_id) in [
    (0x7201u64, &BAD_ABI_BINDINGS, BAD_ABI_PROFILE),
    (0x7202u64, &BAD_SCHEMA_BINDINGS, BAD_SCHEMA_PROFILE),
    (0x7203u64, &MISSING_BINDINGS, MISSING_PROFILE)
  ] {
    let (metadata, module) = services.open_module_retained(session, "native-hook-1.dll").unwrap();
    let bad_provider = provider_for(&services, session, module, metadata, profile_id, MODULE_A, bindings);
    let bad_context = unsafe { NativeExecutionContext::new(bad_provider.as_ref()) };
    let bad_backend = Arc::new(CountingMinHookBackend::<DirectFn>::new());
    assert!(bad_context.prepare_hook::<DirectBinding>(None).is_err());
    assert_eq!(bad_backend.create.load(Ordering::SeqCst), 0);
    drop(bad_context);
    drop(bad_provider);
  }

  run_build(
    1,
    loaders[0],
    &services,
    module_a,
    metadata_a,
    selected_a,
    MODULE_A,
    PROFILE_A,
    direct_detour_a,
    virtual_detour_a,
    &DIRECT_ACCESS_A,
    &VIRTUAL_ACCESS_A,
    &DIRECT_POLICY_A,
    &VIRTUAL_POLICY_A,
    111,
    333
  );
  run_build(
    2,
    loaders[1],
    &services,
    module_b,
    metadata_b,
    selected_b,
    MODULE_B,
    PROFILE_B,
    direct_detour_b,
    virtual_detour_b,
    &DIRECT_ACCESS_B,
    &VIRTUAL_ACCESS_B,
    &DIRECT_POLICY_B,
    &VIRTUAL_POLICY_B,
    222,
    444
  );
  std::mem::forget(loaders);
}
