//! Real-DLL fixture coverage for the DiscordBridge `game.chat` consumer.
//!
//! This deliberately exercises the normal discovery/activation path.  The
//! recording exports are test-only observability for the separately-built
//! fixture DLL; no plugin Rust implementation is called from this module.

#![cfg(windows)]

use super::*;
use andromeda_abi::chat::{AnChatEventV1, AnChatV1, CHAT_ABI_MAJOR, CHAT_ABI_MINOR, CHAT_NAMESPACE};
use andromeda_common::adapters::{ActiveAdapter, SharedEventDrain};
use andromeda_common::chat::ChatService;
use std::sync::Arc;

const CHAT_PLUGIN_ID: &str = "andromeda.example.discordbridge";
const CHAT_DLL_NAME: &str = "andromeda_discordbridge.dll";
const EXPECTED_CONTENT: &str = "fixture.chat|一般|Élodie|こんにちは 🌙";

struct ChatFixtureAdapter {
  identity: BuildIdentity,
  service: Arc<ChatService>
}

impl ActiveAdapter for ChatFixtureAdapter {
  fn identity(&self) -> &BuildIdentity {
    &self.identity
  }

  fn matches_requirement(&self, requirement: &GameRequirement) -> bool {
    requirement
      .game_id
      .as_ref()
      .is_none_or(|id| id == &self.identity.game_id) &&
      requirement
        .version
        .as_ref()
        .is_none_or(|version| version == &self.identity.version) &&
      requirement
        .fingerprint
        .as_ref()
        .is_none_or(|fingerprint| fingerprint == &self.identity.fingerprint)
  }

  fn interfaces(&self) -> Vec<InterfacePublication> {
    vec![self.service.interface_publication()]
  }

  fn event_drain(&self) -> Option<SharedEventDrain> {
    Some(self.service.clone())
  }

  fn deactivate(&self) {}
}

struct ChatFixtureFactory {
  service: Arc<ChatService>
}

impl AdapterFactory for ChatFixtureFactory {
  fn id(&self) -> &GameId {
    // The factory's identity is stable for the complete fixture run.
    static ID: OnceLock<GameId> = OnceLock::new();
    ID.get_or_init(|| GameId::new("fixture.chat").expect("fixture game id"))
  }

  fn prepare(&self, _observation: &ProcessObservation, _services: &AdapterServices) -> ProbeResult {
    ProbeResult::Verified(Arc::new(ChatFixtureAdapter {
      identity: BuildIdentity {
        game_id: self.id().clone(),
        version: "fixture-chat-v1".to_owned(),
        fingerprint: "fixture-chat-digest".to_owned()
      },
      service: self.service.clone()
    }))
  }
}

fn install_chat_fixture() -> Arc<ChatService> {
  let service = ChatService::new(Default::default(), crate::plugins::session_access()).expect("chat service");
  crate::adapters::install_test_factory(
    Arc::new(ChatFixtureFactory {
      service: service.clone()
    }),
    ProcessObservation {
      executable_name: "fixture-chat.exe".to_owned(),
      architecture: "amd64".to_owned(),
      fingerprint: Some("fixture-chat-digest".to_owned()),
      version_hint: Some("fixture-chat-v1".to_owned())
    },
    crate::composition::adapter_services(),
    crate::plugins::session_runtime_access()
  );
  service
}

fn query_chat(session: &Arc<Session>, major: u32) -> (*const c_void, AnStatus) {
  let mut output = ptr::null();
  let status = with_callback_scope(session.id, CallbackKind::Start, || unsafe {
    host_query(
      session.context(),
      an_str(CHAT_NAMESPACE),
      major,
      CHAT_ABI_MINOR,
      size_of::<AnChatV1>() as u32,
      &mut output
    )
  });
  (output, status)
}

fn pull_chat(table: &AnChatV1, context: *mut c_void, buffer: &mut [u8]) -> (AnStatus, AnChatEventV1) {
  let mut event = AnChatEventV1::default();
  let status = unsafe {
    table.pull.expect("chat pull")(
      context,
      &mut event,
      size_of::<AnChatEventV1>() as u32,
      buffer.as_mut_ptr(),
      buffer.len() as u32
    )
  };
  (status, event)
}

fn event_text(event: &AnChatEventV1, buffer: &[u8]) -> String {
  let source = &buffer[event.source_offset as usize..(event.source_offset + event.source_len) as usize];
  let channel = &buffer[event.channel_offset as usize..(event.channel_offset + event.channel_len) as usize];
  let sender = &buffer[event.sender_offset as usize..(event.sender_offset + event.sender_len) as usize];
  let text = &buffer[event.text_offset as usize..(event.text_offset + event.text_len) as usize];
  format!(
    "{}|{}|{}|{}",
    std::str::from_utf8(source).expect("source utf8"),
    std::str::from_utf8(channel).expect("channel utf8"),
    std::str::from_utf8(sender).expect("sender utf8"),
    std::str::from_utf8(text).expect("text utf8")
  )
}

#[test]
fn real_discordbridge_chat_dll_consumes_owned_utf8_and_honors_session_boundaries() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let directory = std::env::var("ANDROMEDA_DISCORDBRIDGE_CHAT_PLUGIN_DIR")
    .expect("ANDROMEDA_DISCORDBRIDGE_CHAT_PLUGIN_DIR must point to a staged fixture");
  let directory = PathBuf::from(directory);
  assert!(
    directory.join(CHAT_DLL_NAME).is_file(),
    "prepared fixture must contain {CHAT_DLL_NAME}: {}",
    directory.display()
  );

  // The absent-provider control must run before the fixture adapter publishes
  // game.chat; it is not a filtered query against the positive provider.
  let absent_session = create_session().expect("absent-provider session");
  let (absent, absent_status) = query_chat(&absent_session, CHAT_ABI_MAJOR);
  assert_eq!(absent_status, AN_STATUS_NOT_FOUND);
  assert!(absent.is_null());
  absent_session.revoke();

  let service = install_chat_fixture();
  let session_a = create_session().expect("independent session A");
  let session_b = create_session().expect("independent session B");
  assert_eq!(service.activate_session(session_a.id), AN_OK);
  assert_eq!(service.activate_session(session_b.id), AN_OK);

  let (wrong_major, wrong_major_status) = query_chat(&session_a, CHAT_ABI_MAJOR + 1);
  assert_eq!(wrong_major_status, AN_STATUS_VERSION);
  assert!(wrong_major.is_null());

  let loader_thread = std::thread::spawn(move || load_worker(directory));
  loader_thread.join().expect("plugin loader worker");
  let context = egui::Context::default();
  draw_lifecycle_frame(&context);
  {
    let manager = lock_manager();
    let record = manager.plugins.get(CHAT_PLUGIN_ID).expect("real chat plugin record");
    assert_eq!(record.lifecycle, Lifecycle::Active, "chat plugin should activate");
  }

  let sequence = {
    let source = String::from("fixture.chat");
    let channel = String::from("一般");
    let sender = String::from("Élodie");
    let text = String::from("こんにちは 🌙");
    let sequence = service
      .publish(
        source.as_bytes(),
        channel.as_bytes(),
        sender.as_bytes(),
        text.as_bytes()
      )
      .expect("fixture chat publication");
    drop(source);
    drop(channel);
    drop(sender);
    drop(text);
    sequence
  };

  let (chat_pointer, status) = query_chat(&session_a, CHAT_ABI_MAJOR);
  assert_eq!(status, AN_OK);
  let table = unsafe { &*(chat_pointer as *const AnChatV1) };
  let mut short = [0u8; 1];
  let (short_status, short_event) = pull_chat(table, session_a.context(), &mut short);
  assert_eq!(short_status, andromeda_abi::AN_STATUS_BUFFER_TOO_SMALL);
  assert_eq!(short_event.sequence, sequence);
  assert_eq!(
    short_event.buffer_len as usize,
    "fixture.chat一般Élodieこんにちは 🌙".len()
  );
  let mut a_buffer = vec![0u8; short_event.buffer_len as usize];
  let (a_status, a_event) = pull_chat(table, session_a.context(), &mut a_buffer);
  assert_eq!(a_status, AN_OK);
  assert_eq!(event_text(&a_event, &a_buffer), EXPECTED_CONTENT);
  assert_eq!(a_event.sequence, sequence);

  let (chat_pointer_b, status_b) = query_chat(&session_b, CHAT_ABI_MAJOR);
  assert_eq!(status_b, AN_OK);
  let table_b = unsafe { &*(chat_pointer_b as *const AnChatV1) };
  let mut b_buffer = vec![0u8; a_event.buffer_len as usize];
  let (b_status, b_event) = pull_chat(table_b, session_b.context(), &mut b_buffer);
  assert_eq!(b_status, AN_OK);
  assert_eq!(event_text(&b_event, &b_buffer), EXPECTED_CONTENT);
  assert_eq!(b_event.sequence, sequence, "independent cursors see the same event");

  draw_lifecycle_frame(&context);
  let (recorded_count, recorded_utf8, stop_count_export, last_sequence) = {
    let manager = lock_manager();
    let record = manager.plugins.get(CHAT_PLUGIN_ID).expect("chat plugin record");
    let count: unsafe extern "C" fn() -> u64 =
      unsafe { fixture_getter(record, b"andromeda_discord_bridge_recorded_count\0") };
    let recorded: unsafe extern "C" fn(*mut u8, u32) -> u32 =
      unsafe { fixture_getter(record, b"andromeda_discord_bridge_recorded_utf8\0") };
    let stops: unsafe extern "C" fn() -> u64 =
      unsafe { fixture_getter(record, b"andromeda_discord_bridge_stop_count\0") };
    let sequence: unsafe extern "C" fn() -> u64 =
      unsafe { fixture_getter(record, b"andromeda_discord_bridge_last_sequence\0") };
    (unsafe { count() }, recorded, stops, unsafe { sequence() })
  };
  assert_eq!(recorded_count, 1);
  assert_eq!(last_sequence, sequence);
  let required = unsafe { recorded_utf8(ptr::null_mut(), 0) } as usize;
  let mut recorded_bytes = vec![0u8; required];
  let copied = unsafe { recorded_utf8(recorded_bytes.as_mut_ptr(), recorded_bytes.len() as u32) } as usize;
  assert_eq!(copied, required);
  let expected_json = format!("{{\"content\":\"{EXPECTED_CONTENT}\",\"allowed_mentions\":{{\"parse\":[]}}}}");
  assert_eq!(
    recorded_bytes,
    expected_json.as_bytes(),
    "recorded sink bytes are exact JSON UTF-8"
  );
  let payload: serde_json::Value = serde_json::from_slice(&recorded_bytes).expect("recorded JSON payload");
  assert_eq!(payload["content"], EXPECTED_CONTENT);
  assert_eq!(payload["allowed_mentions"]["parse"], serde_json::json!([]));

  let wrong_thread_status = std::thread::spawn(move || {
    let mut output = ptr::null();
    let query = unsafe {
      host_query(
        session_a.context(),
        an_str(CHAT_NAMESPACE),
        CHAT_ABI_MAJOR,
        CHAT_ABI_MINOR,
        size_of::<AnChatV1>() as u32,
        &mut output
      )
    };
    if query != AN_OK || output.is_null() {
      return query;
    }
    let table = unsafe { &*(output as *const AnChatV1) };
    let mut buffer = [0u8; 64];
    pull_chat(table, session_a.context(), &mut buffer).0
  })
  .join()
  .expect("wrong-thread query");
  assert_eq!(wrong_thread_status, AN_STATUS_REVOKED);
  session_b.revoke();
  let (revoked, revoked_status) = query_chat(&session_b, CHAT_ABI_MAJOR);
  assert_eq!(revoked_status, AN_STATUS_REVOKED);
  assert!(revoked.is_null());

  request_disable(CHAT_PLUGIN_ID);
  draw_lifecycle_frame(&context);
  let stops = {
    let manager = lock_manager();
    let record = manager
      .plugins
      .get(CHAT_PLUGIN_ID)
      .expect("disabled chat plugin record");
    record.stop_calls
  };
  let resident = installed_plugins()
    .into_iter()
    .find(|view| view.id == CHAT_PLUGIN_ID)
    .expect("chat inventory")
    .resident;
  assert_eq!(stops, 1, "disable calls plugin stop once");
  assert_eq!(
    unsafe { stop_count_export() },
    1,
    "fixture stop export observes exactly one stop"
  );
  assert!(resident, "disabled fixture DLL remains resident");

  let count_before_post_stop = recorded_count;
  let _ = service.publish(b"fixture.chat", "一般".as_bytes(), b"post-stop", b"ignored");
  draw_lifecycle_frame(&context);
  let count_after_post_stop = {
    let manager = lock_manager();
    let record = manager
      .plugins
      .get(CHAT_PLUGIN_ID)
      .expect("resident chat plugin record");
    let count: unsafe extern "C" fn() -> u64 =
      unsafe { fixture_getter(record, b"andromeda_discord_bridge_recorded_count\0") };
    unsafe { count() }
  };
  assert_eq!(
    count_after_post_stop, count_before_post_stop,
    "stopped plugin cannot consume later events"
  );

  let session_c = create_session().expect("overflow cursor session");
  assert_eq!(service.activate_session(session_c.id), AN_OK);
  for index in 0..129 {
    let text = format!("overflow-c-{index}");
    service
      .publish(b"fixture.chat", "一般".as_bytes(), b"overflow", text.as_bytes())
      .expect("overflow C publication");
  }
  let (c_pointer, c_status) = query_chat(&session_c, CHAT_ABI_MAJOR);
  assert_eq!(c_status, AN_OK);
  let c_table = unsafe { &*(c_pointer as *const AnChatV1) };
  let mut overflow_buffer = vec![0u8; 64];
  let (overflow_status, overflow_event) = pull_chat(c_table, session_c.context(), &mut overflow_buffer);
  assert_eq!(overflow_status, AN_OK);
  assert_eq!(
    overflow_event.skipped, 1,
    "ring overflow reports the exact skipped count"
  );

  println!(
    "DISCORDBRIDGE_CHAT_HOST_BODY_DONE plugin=real_dll content=utf8_exact count=1 sequence={sequence} independent_cursors=verified short_retry=verified absent_and_wrong_major=verified wrong_thread_and_revoked=verified stopped_once=1 resident=1 post_stop=unchanged"
  );
  reset_test_state();
}
