//! Actual installed chat detour execution with an independently compiled C consumer.
use super::*;
use crate::{
  FFXIV_SOURCE_PROFILE,
  chat::{TestChatBackendFailure, arm_test_chat_backend},
  game_api::{GAME_API_SESSION_ID, factory_with_test_catalog, test_chat_group},
  native_runtime::FfxivNativeRuntime,
  profiles,
  registry::GameRegistry
};
use andromeda_abi::{
  ABI_MAJOR, ABI_MINOR, AN_OK, AN_STATUS_NOT_FOUND, AnHeader, AnHostV1, AnQueryInterfaceFn, AnStatus, AnStr
};
use andromeda_common::{
  adapters::{AdapterServices, ProbeResult, ProcessObservation, SessionAccess, UiRequest, UiRequestSink},
  commands::CommandService,
  services::{CommonServices, HookGroup}
};
use andromeda_ffxiv_api::native::bindings::{
  PINNED_PROFILE_ID, SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_ENTRY, ShellCommandsTryInvokeDebugCommandBinding
};
use andromeda_native::support::{Binding, BindingEntry, BindingRoute, DirectRoute, Signature, TargetDomain};
use andromeda_native::{GenericBuildProfile, support::BindingProfile};
use std::{ffi::c_void, mem::size_of, sync::Arc};
use windows::{
  Win32::{
    Foundation::HMODULE,
    System::{
      Diagnostics::Debug::ReadProcessMemory,
      LibraryLoader::{GetProcAddress, LoadLibraryW},
      Threading::GetCurrentProcess
    }
  },
  core::{PCSTR, PCWSTR}
};

unsafe fn export<F: Copy>(module: u64, name: &'static [u8]) -> F {
  let address = unsafe { GetProcAddress(HMODULE(module as *mut _), PCSTR(name.as_ptr())) }.expect("fixture export");
  unsafe { std::mem::transmute_copy(&address) }
}

struct FixtureUi;
static CANCEL_GROUP: OnceLock<HookGroup> = OnceLock::new();
unsafe extern "C" fn cancel_in_original() {
  CANCEL_GROUP.get().unwrap().cancel();
}
impl UiRequestSink for FixtureUi {
  fn request(&self, _: UiRequest) {}
}

struct FixtureSessions;
impl SessionAccess for FixtureSessions {
  fn validate(&self, context: *mut c_void) -> Result<u64, AnStatus> {
    (!context.is_null())
      .then_some(1)
      .ok_or(andromeda_abi::AN_STATUS_REVOKED)
  }
}

fn controlled_chat_signature(address: u64) -> Signature<'static> {
  let mut bytes = [0u8; 24];
  let mut read = 0usize;
  assert!(unsafe {
    ReadProcessMemory(
      GetCurrentProcess(),
      address as *const c_void,
      bytes.as_mut_ptr().cast(),
      bytes.len(),
      Some(&mut read)
    )
    .is_ok()
  });
  assert_eq!(read, bytes.len());
  let mask = vec![0xff; bytes.len()];
  Signature::new(Box::leak(Box::new(bytes)), Box::leak(mask.into_boxed_slice()))
}

#[test]
fn production_chat_install_fault_closes_owner_but_keeps_native_and_common_alive() {
  let services = CommonServices::new();
  let (metadata, retained) = services
    .open_module_retained(GAME_API_SESSION_ID, "kernel32.dll")
    .unwrap();
  let target: unsafe extern "system" fn() = unsafe { export(metadata.handle, b"GetTickCount64\0") };
  let signature = controlled_chat_signature(target as *const () as usize as u64);
  let entry = BindingEntry::new(
    SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_ENTRY.id,
    SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_ENTRY.abi,
    SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_ENTRY.layout,
    BindingRoute::Direct(DirectRoute {
      module_id: 0xe734,
      signature,
      domain: TargetDomain::MainExecutable
    })
  );
  assert!(entry.compatible_with(&ShellCommandsTryInvokeDebugCommandBinding::SPEC));
  let entries = Box::leak(Box::new([entry]));
  let bindings = Box::leak(Box::new(BindingProfile::new(PINNED_PROFILE_ID, entries)));
  let fingerprint = profiles::ffxiv_identity(metadata.sha256);
  let generic = Box::leak(Box::new(GenericBuildProfile {
    fingerprint: fingerprint.clone(),
    opaque_version: Some(FFXIV_SOURCE_PROFILE.version.to_owned()),
    bindings
  }));
  let mut profile = profiles::PINNED_METADATA_PROFILE.clone();
  profile.generic = Some(generic);
  profile.fingerprint = fingerprint;
  profile.chat = Some(profiles::canonical_chat_projection());
  profile.test_only = true;
  profile.selectable = true;
  let catalog = Box::leak(Box::new([profile]));
  let locator = Arc::new(move |_: &CommonServices, _: u64| Ok((metadata, retained.clone())));
  let factory = factory_with_test_catalog(catalog, Some(locator));
  let adapter_services = AdapterServices::new(services, Arc::new(FixtureSessions), Arc::new(FixtureUi));
  let observation = ProcessObservation {
    executable_name: String::from("ffxiv_dx11.exe"),
    architecture: String::from("amd64"),
    fingerprint: None,
    version_hint: None
  };
  let ProbeResult::Verified(adapter) = factory.prepare_with_version_reader(&observation, &adapter_services, || {
    Some(FFXIV_SOURCE_PROFILE.version.to_owned())
  }) else {
    panic!("test catalog must construct the selected adapter")
  };
  let runtime = crate::game_api::test_runtime().expect("factory-owned runtime witness");
  runtime
    .context()
    .unwrap()
    .prepare_hook::<ShellCommandsTryInvokeDebugCommandBinding>(None)
    .expect("controlled chat target resolves in selected runtime");

  let context = Box::into_raw(Box::new(1u8)) as *mut c_void;
  let drain = adapter.event_drain().expect("adapter event drain");
  drain.bind_session(1, context as usize).unwrap();
  assert_eq!(drain.activate_session(1), AN_OK);
  let publications = adapter.interfaces();
  let native = publications
    .iter()
    .find(|publication| publication.namespace == "game.ffxiv.native")
    .expect("native publication")
    .provider
    .clone();
  let commands = publications
    .iter()
    .find(|publication| publication.namespace == andromeda_abi::commands::COMMANDS_NAMESPACE)
    .expect("commands publication")
    .provider
    .clone();
  assert!(native.resolve(context).is_ok());
  assert!(commands.resolve(context).is_ok());

  // This is the production adapter install path. The cfg(test) backend seam
  // is typed and one-shot; it replaces only this chat install's backend and
  // reports the backend's explicit no-change classification.
  arm_test_chat_backend(TestChatBackendFailure::CreateNoChange);
  adapter.install_hooks().expect("route-local chat failure is non-fatal");

  assert!(test_chat_group().expect("recorded chat group").is_cancelled());
  assert!(native.resolve(context).is_ok(), "selected native owner remains healthy");
  assert!(
    commands.resolve(context).is_err(),
    "failed chat route closes its command owner"
  );
  drain.close_session(1);
}

struct HostState {
  commands: Arc<CommandService>
}

unsafe extern "C" fn query_commands(
  context: *mut c_void,
  name: AnStr,
  requested_major: u32,
  min_minor: u32,
  min_size: u32,
  output: *mut *const c_void
) -> AnStatus {
  if context.is_null() ||
    output.is_null() ||
    name.ptr.is_null() ||
    requested_major != 1 ||
    min_minor > 0 ||
    min_size as usize > size_of::<andromeda_abi::commands::AnCommandsV1>()
  {
    return andromeda_abi::AN_STATUS_INVALID_ARGUMENT;
  }
  let bytes = unsafe { std::slice::from_raw_parts(name.ptr, name.len as usize) };
  if bytes != andromeda_abi::commands::COMMANDS_NAMESPACE.as_bytes() {
    return AN_STATUS_NOT_FOUND;
  }
  let state = unsafe { &*(context as *const HostState) };
  let table = state.commands.interface_publication().provider.resolve(context);
  match table {
    Ok(table) => {
      unsafe {
        *output = table.as_ptr();
      }
      AN_OK
    }
    Err(status) => status
  }
}

fn native_fixture(
  recovered: bool
) -> (
  CommonServices,
  andromeda_abi::AnModuleV1,
  Arc<FfxivNativeRuntime<'static>>,
  GameRegistry
) {
  let path = std::env::var("ANDROMEDA_FFXIV_CHAT_PRODUCER_DLL").expect("fixture DLL path");
  let wide = path.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
  let module = unsafe { LoadLibraryW(PCWSTR(wide.as_ptr())) }.expect("load fixture");
  let services = CommonServices::new();
  let (metadata, retained) = services.open_module_retained(0xe732, "chat-producer.dll").unwrap();
  assert_eq!(metadata.handle, module.0 as u64);
  let reset = unsafe { export::<unsafe extern "system" fn()>(metadata.handle, b"producer_chat_reset\0") };
  unsafe { reset() };

  let fingerprint = profiles::ffxiv_identity(metadata.sha256);
  let mut entry = *SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_ENTRY;
  if recovered {
    let generated = andromeda_ffxiv_api::native::recovered33::binding_metadata::ENTRY_fba0b11602ba;
    // Fixture caller route, recovered generated ABI/layout. No function pointer
    // is converted between the two families.
    entry = BindingEntry::new(generated.id, generated.abi, generated.layout, entry.route);
  }
  let entries = Box::leak(Box::new([entry]));
  let bindings = Box::leak(Box::new(BindingProfile::new(PINNED_PROFILE_ID, entries)));
  let generic = Box::leak(Box::new(GenericBuildProfile {
    fingerprint: fingerprint.clone(),
    opaque_version: None,
    bindings
  }));
  let mut profile = profiles::PINNED_METADATA_PROFILE.clone();
  profile.generic = Some(generic);
  profile.fingerprint = fingerprint.clone();
  profile.chat = Some(profiles::canonical_chat_projection());
  profile.test_only = true;
  profile.selectable = true;
  if recovered {
    profile = crate::recovered33::fixture::profile(fingerprint.clone(), bindings, 1);
    profile.chat = Some(profiles::canonical_chat_projection());
  }
  let version = profile
    .generic
    .unwrap()
    .opaque_version
    .as_deref()
    .unwrap_or(FFXIV_SOURCE_PROFILE.version);
  if !recovered {
    // The registry checks version consistency even for controlled records.
    profile.generic = Some(Box::leak(Box::new(GenericBuildProfile {
      fingerprint: fingerprint.clone(),
      opaque_version: Some(version.into()),
      bindings
    })));
  }
  let catalog = Box::leak(Box::new([profile]));
  let authorization = FfxivNativeRuntime::select_test_catalog(catalog, &fingerprint).unwrap();
  let runtime =
    Arc::new(FfxivNativeRuntime::new(services.clone(), 0xe732, retained.clone(), &fingerprint, authorization).unwrap());
  let locator = move |_: &CommonServices, _: u64| Ok((metadata, retained.clone()));
  let registry =
    GameRegistry::from_services_with_locator(services.clone(), 0xe732, version, catalog, Some(&locator)).unwrap();
  (services, metadata, runtime, registry)
}

unsafe fn read_probes(
  chat_probe: unsafe extern "system" fn(*mut u64),
  consumer_probe: unsafe extern "C" fn(*mut u64),
  chat: &mut [u64; 8],
  consumer: &mut [u64; 5]
) {
  unsafe {
    chat_probe(chat.as_mut_ptr());
    consumer_probe(consumer.as_mut_ptr());
  }
}

#[test]
#[ignore = "requires independently compiled chat_producer.c + commands_client.c DLL; run the chat fixture driver"]
fn real_installed_chat_hook_dispatches_c_consumer() {
  run_installed_chat(false);
}

#[test]
#[ignore = "requires independently compiled chat producer; run each family in a fresh process"]
fn recovered33_installed_chat_hook_dispatches_c_consumer() {
  run_installed_chat(true);
}

fn run_installed_chat(recovered: bool) {
  let (services, metadata, runtime, registry) = native_fixture(recovered);
  let commands = CommandService::new(andromeda_native::support::Admission::new(), Arc::new(FixtureSessions)).unwrap();
  let host_state = Box::leak(Box::new(HostState {
    commands: commands.clone()
  }));
  let context = host_state as *mut HostState as *mut c_void;
  commands.bind_session(1, context as usize).unwrap();
  let host = AnHostV1 {
    header: AnHeader {
      struct_size: size_of::<AnHostV1>() as u32,
      major: ABI_MAJOR,
      minor: ABI_MINOR
    },
    session_context: context,
    log: None,
    query_interface: Some(query_commands as AnQueryInterfaceFn)
  };
  let begin =
    unsafe { export::<unsafe extern "C" fn(*const AnHostV1) -> AnStatus>(metadata.handle, b"commands_client_begin\0") };
  let probe = unsafe { export::<unsafe extern "C" fn(*mut u64)>(metadata.handle, b"commands_client_probe\0") };
  let end = unsafe { export::<unsafe extern "C" fn() -> AnStatus>(metadata.handle, b"commands_client_end\0") };
  assert_eq!(unsafe { begin(&host) }, AN_OK);
  assert_eq!(commands.activate_session(1), AN_OK);

  let _ = min_hook_rs::initialize();
  let target = registry.verified_chat_target(runtime.clone()).unwrap();
  let group = HookGroup::new().unwrap();
  assert!(try_install_verified_chat_hook(Ok(target), Arc::new(FixtureUi), commands.clone(), group.clone()).unwrap());

  let reset = unsafe { export::<unsafe extern "system" fn()>(metadata.handle, b"producer_chat_reset\0") };
  let result = unsafe {
    export::<unsafe extern "system" fn(*const u8, u64, u64, u64, u64) -> i32>(metadata.handle, b"producer_run_chat\0")
  };
  let set_original = unsafe { export::<unsafe extern "system" fn(i32)>(metadata.handle, b"producer_chat_result\0") };
  let chat_probe = unsafe { export::<unsafe extern "system" fn(*mut u64)>(metadata.handle, b"producer_chat_probe\0") };
  let nest = unsafe { export::<unsafe extern "C" fn()>(metadata.handle, b"producer_chat_nest\0") };
  let nested_result =
    unsafe { export::<unsafe extern "C" fn() -> i32>(metadata.handle, b"producer_chat_nested_result\0") };
  let on_original =
    unsafe { export::<unsafe extern "C" fn(unsafe extern "C" fn())>(metadata.handle, b"producer_chat_on_original\0") };
  let mut chat = [0u64; 8];
  let mut consumer = [0u64; 5];
  let this = 0x1111_u64;
  let ui = 0x2222_u64;
  let matching = b"/MiXeD_ToKeN   exact bytes: [a=b]  \0";
  let invoke = |payload: &[u8], used: u64| unsafe { result(payload.as_ptr(), payload.len() as u64, used, this, ui) };

  unsafe {
    reset();
    set_original(0);
  }
  assert_eq!(
    invoke(matching, matching.len() as u64),
    0,
    "pre-handled original result is preserved"
  );
  unsafe {
    read_probes(chat_probe, probe, &mut chat, &mut consumer);
  }
  assert_eq!(chat[0], 1);
  assert_eq!(consumer[0], 0);

  unsafe {
    reset();
    set_original(-1);
  }
  assert_eq!(
    invoke(matching, matching.len() as u64),
    0,
    "matching command is consumed"
  );
  unsafe {
    read_probes(chat_probe, probe, &mut chat, &mut consumer);
  }
  assert_eq!(chat[0], 1);
  assert_eq!(chat[1], this);
  assert_eq!(chat[2], this);
  assert_eq!(chat[3], chat[4], "original received the untouched message pointer");
  assert_eq!(chat[5], ui);
  assert_eq!(chat[6], ui);
  assert_eq!(
    consumer[..4],
    [1, 0, 11, 22],
    "C consumer observed copied token and exact argument tail"
  );
  assert_eq!(consumer[4], chat[7], "callback ran on the native caller thread");
  assert_ne!(consumer[4], 0);

  unsafe {
    reset();
    set_original(-1);
  }
  let unmatched = b"/unknown args\0";
  assert_eq!(invoke(unmatched, unmatched.len() as u64), -1);
  unsafe {
    read_probes(chat_probe, probe, &mut chat, &mut consumer);
  }
  assert_eq!(chat[0], 1);
  assert_eq!(consumer[0], 1, "unmatched command does not call the C consumer");

  unsafe {
    reset();
    set_original(-1);
  }
  let malformed = b"/mixed_token no terminator";
  assert_eq!(invoke(malformed, malformed.len() as u64), -1);
  unsafe {
    read_probes(chat_probe, probe, &mut chat, &mut consumer);
  }
  assert_eq!(chat[0], 1);
  assert_eq!(consumer[0], 1, "malformed command is original-only");

  for original in [i32::MIN, -2, 1, i32::MAX] {
    unsafe {
      reset();
      set_original(original);
    }
    assert_eq!(invoke(matching, matching.len() as u64), original);
    unsafe {
      read_probes(chat_probe, probe, &mut chat, &mut consumer);
    }
    assert_eq!(chat[0], 1);
    assert_eq!(consumer[0], 1);
  }
  unsafe {
    reset();
    nest();
  }
  assert_eq!(invoke(matching, matching.len() as u64), 0);
  assert_eq!(
    unsafe { nested_result() },
    -1,
    "nested hook chains original without policy"
  );
  unsafe {
    read_probes(chat_probe, probe, &mut chat, &mut consumer);
  }
  assert_eq!(chat[0], 2);
  assert_eq!(consumer[0], 2, "only the outer invocation dispatches");
  assert!(CANCEL_GROUP.set(group).is_ok());
  unsafe {
    reset();
    on_original(cancel_in_original);
  }
  assert_eq!(invoke(matching, matching.len() as u64), -1);
  unsafe {
    read_probes(chat_probe, probe, &mut chat, &mut consumer);
  }
  assert_eq!(chat[0], 1);
  assert_eq!(consumer[0], 2, "policy must observe cancellation by original");

  runtime.provider().admission().close();
  unsafe {
    reset();
    set_original(-1);
  }
  assert_eq!(
    invoke(matching, matching.len() as u64),
    -1,
    "provider revoke preserves original result"
  );
  unsafe {
    read_probes(chat_probe, probe, &mut chat, &mut consumer);
  }
  assert_eq!(chat[0], 1);
  assert_eq!(consumer[0], 2);

  runtime.deactivate();
  unsafe {
    reset();
    set_original(-1);
  }
  assert_eq!(
    invoke(matching, matching.len() as u64),
    -1,
    "runtime revoke preserves original result"
  );
  unsafe {
    read_probes(chat_probe, probe, &mut chat, &mut consumer);
  }
  assert_eq!(chat[0], 1);
  assert_eq!(consumer[0], 2);

  deactivate_chat_hooks();
  unsafe {
    reset();
    set_original(-1);
  }
  assert_eq!(
    invoke(matching, matching.len() as u64),
    -1,
    "stopped hook is original-only"
  );
  unsafe {
    read_probes(chat_probe, probe, &mut chat, &mut consumer);
  }
  assert_eq!(chat[0], 1);
  assert_eq!(consumer[0], 2);
  assert_eq!(unsafe { end() }, AN_OK);
  commands.close_session(1);
  println!(
    "CHAT_COMMANDS_NATIVE_BODY_DONE installed=actual_minhook c_consumer=game.commands signed_results=5 token=lowercase args=exact caller_thread=verified reentry=original_only cancellation=original_only revoke=original_only stop=original_only"
  );
  let _ = services;
}
