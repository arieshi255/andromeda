//! Actual installed chat detour execution with an independently compiled C consumer.
use super::*;
use crate::{FFXIV_SOURCE_PROFILE, native_runtime::FfxivNativeRuntime, profiles, registry::GameRegistry};
use andromeda_abi::{
  ABI_MAJOR, ABI_MINOR, AN_OK, AN_STATUS_NOT_FOUND, AnHeader, AnHostV1, AnQueryInterfaceFn, AnStatus, AnStr
};
use andromeda_common::{
  adapters::{SessionAccess, UiRequest, UiRequestSink},
  commands::CommandService,
  services::{CommonServices, HookGroup}
};
use andromeda_ffxiv_api::native::bindings::{PINNED_PROFILE_ID, SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_ENTRY};
use andromeda_native::{GenericBuildProfile, support::BindingProfile};
use std::{ffi::c_void, mem::size_of, sync::Arc};
use windows::{
  Win32::{
    Foundation::HMODULE,
    System::LibraryLoader::{GetProcAddress, LoadLibraryW}
  },
  core::{PCSTR, PCWSTR}
};

unsafe fn export<F: Copy>(module: u64, name: &'static [u8]) -> F {
  let address = unsafe { GetProcAddress(HMODULE(module as *mut _), PCSTR(name.as_ptr())) }.expect("fixture export");
  unsafe { std::mem::transmute_copy(&address) }
}

struct FixtureUi;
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

fn native_fixture() -> (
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
  let entries = Box::leak(Box::new([*SHELL_COMMANDS_TRY_INVOKE_DEBUG_COMMAND_ENTRY]));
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
  let catalog = Box::leak(Box::new([profile]));
  let authorization = FfxivNativeRuntime::select_test_catalog(catalog, &fingerprint).unwrap();
  let runtime =
    Arc::new(FfxivNativeRuntime::new(services.clone(), 0xe732, retained.clone(), &fingerprint, authorization).unwrap());
  let locator = move |_: &CommonServices, _: u64| Ok((metadata, retained.clone()));
  let registry = GameRegistry::from_services_with_locator(
    services.clone(),
    0xe732,
    FFXIV_SOURCE_PROFILE.version,
    catalog,
    Some(&locator)
  )
  .unwrap();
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
  let (services, metadata, runtime, registry) = native_fixture();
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
  assert!(try_install_verified_chat_hook(Ok(target), Arc::new(FixtureUi), commands.clone(), group).unwrap());

  let reset = unsafe { export::<unsafe extern "system" fn()>(metadata.handle, b"producer_chat_reset\0") };
  let result = unsafe {
    export::<unsafe extern "system" fn(*const u8, u64, u64, u64, u64) -> i32>(metadata.handle, b"producer_run_chat\0")
  };
  let set_original = unsafe { export::<unsafe extern "system" fn(i32)>(metadata.handle, b"producer_chat_result\0") };
  let chat_probe = unsafe { export::<unsafe extern "system" fn(*mut u64)>(metadata.handle, b"producer_chat_probe\0") };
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
  assert_eq!(consumer[0], 1);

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
  assert_eq!(consumer[0], 1);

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
  assert_eq!(consumer[0], 1);
  assert_eq!(unsafe { end() }, AN_OK);
  commands.close_session(1);
  println!(
    "CHAT_COMMANDS_NATIVE_BODY_DONE installed=actual_minhook c_consumer=game.commands token=lowercase args=exact caller_thread=verified revoke=original_only stop=original_only"
  );
  let _ = services;
}
