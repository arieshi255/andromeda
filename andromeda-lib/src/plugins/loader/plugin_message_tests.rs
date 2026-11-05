//! Real-DLL fixture coverage for the host-owned `plugin.messages` route.
//!
//! The fixture DLLs are staged outside the checkout.  The publisher and
//! consumer are loaded through the normal discovery worker, so this test does
//! not substitute a direct broker enqueue for the native ABI path.

#![cfg(windows)]

use super::*;
use andromeda_abi::plugin_messages::{
  AnPluginMessageV1, AnPluginMessagesV1, PLUGIN_MESSAGES_ABI_MAJOR, PLUGIN_MESSAGES_NAMESPACE
};
use andromeda_abi::{AN_OK, AN_STATUS_NOT_FOUND, AN_STATUS_REVOKED, AnStr};
use andromeda_common::config::AndromedaConfig;
use std::{fs, mem::size_of, path::PathBuf, ptr, sync::Arc, time::Duration};
use windows::{Win32::System::LibraryLoader::GetProcAddress, core::PCSTR};

const FIXTURE_ENV: &str = "ANDROMEDA_PLUGIN_MESSAGES_PLUGIN_DIR";
const PUBLISHER_ID_ENV: &str = "ANDROMEDA_PLUGIN_MESSAGES_PUBLISHER_ID";
const RECEIVER_ID_ENV: &str = "ANDROMEDA_PLUGIN_MESSAGES_RECEIVER_ID";
const PUBLISHER_ID: &str = "andromeda.fixture.plugin_messages.publisher";
const RECEIVER_ID: &str = "andromeda.fixture.plugin_messages.consumer";
const PUBLISHER_STATUS_EXPORT: &[u8] = b"andromeda_plugin_messages_publisher_status\0";
const PUBLISHER_STOP_COUNT_EXPORT: &[u8] = b"andromeda_plugin_messages_publisher_stop_count\0";
const PUBLISHER_STOP_STATUS_EXPORT: &[u8] = b"andromeda_plugin_messages_publisher_stop_send_status\0";
const CONSUMER_COUNT_EXPORT: &[u8] = b"andromeda_plugin_messages_consumer_count\0";
const CONSUMER_BYTES_EXPORT: &[u8] = b"andromeda_plugin_messages_consumer_bytes\0";

fn fixture_ids() -> (&'static str, &'static str) {
  let publisher = std::env::var(PUBLISHER_ID_ENV).unwrap_or_else(|_| PUBLISHER_ID.to_owned());
  let receiver = std::env::var(RECEIVER_ID_ENV).unwrap_or_else(|_| RECEIVER_ID.to_owned());
  // The IDs are borrowed only for the duration of this test process.  Keeping
  // the environment-controlled fixture names in owned storage avoids adding
  // any production configuration or home-directory writes.
  (
    Box::leak(publisher.into_boxed_str()),
    Box::leak(receiver.into_boxed_str())
  )
}

fn staged_manifest(directory: &std::path::Path, id: &str) -> (PathBuf, PathBuf) {
  let mut manifests = fs::read_dir(directory)
    .expect("plugin-message fixture directory")
    .filter_map(Result::ok)
    .map(|entry| entry.path())
    .filter(|path| {
      path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("json"))
    })
    .collect::<Vec<_>>();
  manifests.sort();
  for manifest in manifests {
    let manifest_path = manifest.canonicalize().expect("canonical fixture manifest");
    let contents = fs::read_to_string(&manifest_path).expect("fixture manifest contents");
    let Ok(parsed) = serde_json::from_str::<PluginManifest>(&contents) else {
      continue;
    };
    if parsed.id == id {
      let binary = resolve_binary(
        directory.canonicalize().expect("canonical fixture directory").as_path(),
        &parsed.binary
      )
      .expect("canonical fixture binary");
      return (manifest_path, binary);
    }
  }
  panic!("fixture manifest not found for {id}");
}

fn fixture_config(directory: &std::path::Path, publisher: &str, receiver: &str) -> AndromedaConfig {
  let (publisher_manifest, publisher_binary) = staged_manifest(directory, publisher);
  let (receiver_manifest, receiver_binary) = staged_manifest(directory, receiver);
  serde_json::from_value(serde_json::json!({
    "devBuild": true,
    "latestVersion": "fixture",
    "checkForUpdates": false,
    "plugins": [],
    "seenPlugins": [],
    "pluginMessages": [{
      "publisher": {
        "manifestId": publisher,
        "manifestPath": publisher_manifest,
        "binaryPath": publisher_binary
      },
      "publish": true,
      "receiver": {
        "manifestId": receiver,
        "manifestPath": receiver_manifest,
        "binaryPath": receiver_binary
      },
      "receive": true
    }]
  }))
  .expect("fixture plugin-message configuration")
}

unsafe fn fixture_export<T>(record: &PluginRecord, name: &[u8]) -> T {
  unsafe {
    let address = GetProcAddress(
      windows::Win32::Foundation::HMODULE(record.module._handle as *mut std::ffi::c_void),
      PCSTR(name.as_ptr())
    )
    .expect("fixture export");
    std::mem::transmute_copy(&address)
  }
}

fn query_messages(session: &Arc<Session>) -> (*const std::ffi::c_void, AnStatus) {
  let mut output = ptr::null();
  let status = with_callback_scope(session.id, CallbackKind::Start, || unsafe {
    host_query(
      session.context(),
      an_str(PLUGIN_MESSAGES_NAMESPACE),
      PLUGIN_MESSAGES_ABI_MAJOR,
      0,
      size_of::<AnPluginMessagesV1>() as u32,
      &mut output
    )
  });
  (output, status)
}

#[test]
fn real_publisher_and_consumer_dlls_use_host_owned_plugin_messages() {
  let _lock = TEST_LOCK.lock().unwrap();
  let directory = PathBuf::from(std::env::var(FIXTURE_ENV).expect("staged plugin-message fixture directory"));
  let (publisher_id, receiver_id) = fixture_ids();
  let config = fixture_config(&directory, publisher_id, receiver_id);

  let _service = crate::plugins::loader::plugin_messages_service().unwrap_or_else(|| {
    let service = andromeda_common::plugin_messages::PluginMessagesService::new(crate::plugins::session_access());
    assert!(crate::plugins::loader::install_plugin_messages(service.clone()));
    service
  });
  let _ = crate::plugins::loader::install_plugin_message_policy(&config);
  reset_test_state();

  let loader_thread = std::thread::spawn(move || load_worker(directory));
  loader_thread.join().expect("plugin-message loader worker");
  let context = egui::Context::default();
  draw_lifecycle_frame(&context);
  let count_before_frame = {
    let manager = lock_manager();
    let record = manager.plugins.get(receiver_id).expect("consumer plugin record");
    let count: unsafe extern "C" fn() -> u64 = unsafe { fixture_export(record, CONSUMER_COUNT_EXPORT) };
    unsafe { count() }
  };
  assert_eq!(
    count_before_frame, 0,
    "consumer must not observe a message before its pull frame"
  );
  // Discovery order is intentionally not part of the route contract.  A
  // second real frame lets a receiver observe a publisher that ran later in
  // the first frame without relying on DLL or manifest ordering.
  draw_lifecycle_frame(&context);

  let (publisher, consumer) = {
    let manager = lock_manager();
    let publisher = manager
      .plugins
      .get(publisher_id)
      .expect("publisher plugin record")
      .session
      .clone();
    let consumer = manager
      .plugins
      .get(receiver_id)
      .expect("consumer plugin record")
      .session
      .clone();
    (publisher, consumer)
  };
  let (pointer, status) = query_messages(&consumer);
  assert_eq!(status, AN_OK, "consumer must resolve its active endpoint");
  assert!(!pointer.is_null());
  let consumer_table = unsafe { &*(pointer as *const AnPluginMessagesV1) };
  let consumer_context = consumer.context() as usize;
  let consumer_table = consumer_table as *const AnPluginMessagesV1 as usize;
  let wrong_thread = std::thread::spawn(move || unsafe {
    let mut output = AnPluginMessageV1::default();
    ((*((consumer_table) as *const AnPluginMessagesV1))
      .pull
      .expect("plugin-message pull"))(
      consumer_context as *mut std::ffi::c_void,
      &mut output,
      size_of::<AnPluginMessageV1>() as u32,
      ptr::null_mut(),
      0
    )
  })
  .join()
  .expect("wrong-thread pull");
  assert_eq!(wrong_thread, AN_STATUS_REVOKED, "pull remains render-owner-only");

  let publisher_status: unsafe extern "C" fn() -> i32 = {
    let manager = lock_manager();
    let record = manager.plugins.get(publisher_id).expect("publisher record");
    unsafe { fixture_export(record, PUBLISHER_STATUS_EXPORT) }
  };
  assert_eq!(unsafe { publisher_status() }, AN_OK);

  let consumer_count: unsafe extern "C" fn() -> u64 = {
    let manager = lock_manager();
    let record = manager.plugins.get(receiver_id).expect("consumer record");
    unsafe { fixture_export(record, CONSUMER_COUNT_EXPORT) }
  };
  assert_eq!(unsafe { consumer_count() }, 1, "positive consumer body must run");

  let consumer_bytes: unsafe extern "C" fn(*mut u8, u32) -> u32 = {
    let manager = lock_manager();
    let record = manager.plugins.get(receiver_id).expect("consumer record");
    unsafe { fixture_export(record, CONSUMER_BYTES_EXPORT) }
  };
  let required = unsafe { consumer_bytes(ptr::null_mut(), 0) } as usize;
  let mut bytes = vec![0; required];
  let copied = unsafe { consumer_bytes(bytes.as_mut_ptr(), bytes.len() as u32) } as usize;
  assert_eq!(
    &bytes[..copied],
    "https://example.invalid/é.png\0こんにちは 🌙".as_bytes()
  );
  let consumer_publisher_id: unsafe extern "C" fn() -> u64 = {
    let manager = lock_manager();
    let record = manager.plugins.get(receiver_id).expect("consumer record");
    unsafe { fixture_export(record, b"andromeda_plugin_messages_consumer_publisher_id\0") }
  };
  let consumer_publisher_generation: unsafe extern "C" fn() -> u64 = {
    let manager = lock_manager();
    let record = manager.plugins.get(receiver_id).expect("consumer record");
    unsafe { fixture_export(record, b"andromeda_plugin_messages_consumer_publisher_generation\0") }
  };
  assert_ne!(
    unsafe { consumer_publisher_id() },
    0,
    "publisher identity must be host-assigned"
  );
  assert_ne!(
    unsafe { consumer_publisher_generation() },
    0,
    "publisher generation must be host-assigned"
  );

  let (publisher_pointer, publisher_query_status) = query_messages(&publisher);
  assert_eq!(publisher_query_status, AN_OK);
  let publisher_table = unsafe { &*(publisher_pointer as *const AnPluginMessagesV1) };
  let cached_send = publisher_table.send.expect("plugin-message send");
  publisher.revoke();
  assert_eq!(
    unsafe {
      cached_send(
        publisher.context(),
        AnStr {
          ptr: b"https://example.invalid/revoked.png".as_ptr(),
          len: b"https://example.invalid/revoked.png".len() as u64
        },
        AnStr {
          ptr: b"after revoke".as_ptr(),
          len: b"after revoke".len() as u64
        }
      )
    },
    AN_STATUS_REVOKED,
    "cached publisher table must be revoked"
  );

  assert!(!pointer.is_null());
  assert_eq!(
    publisher.id,
    lock_manager()
      .plugins
      .get(publisher_id)
      .expect("publisher resident")
      .session
      .id
  );
  println!(
    "PLUGIN_MESSAGES_HOST_BODY_DONE publisher=real_dll consumer=real_dll copied_unicode=verified host_identity=verified active_after_start=verified consumed=1"
  );
}

#[test]
fn real_publisher_and_consumer_dlls_are_active_but_default_deny_without_grant() {
  let _lock = TEST_LOCK.lock().unwrap();
  let directory = PathBuf::from(std::env::var(FIXTURE_ENV).expect("staged plugin-message fixture directory"));
  let (publisher_id, receiver_id) = fixture_ids();
  let service = crate::plugins::loader::plugin_messages_service().unwrap_or_else(|| {
    let service = andromeda_common::plugin_messages::PluginMessagesService::new(crate::plugins::session_access());
    assert!(crate::plugins::loader::install_plugin_messages(service.clone()));
    service
  });
  reset_test_state();

  let loader_thread = std::thread::spawn(move || load_worker(directory));
  loader_thread.join().expect("plugin-message loader worker");
  let context = egui::Context::default();
  draw_lifecycle_frame(&context);
  draw_lifecycle_frame(&context);

  {
    let manager = lock_manager();
    assert_eq!(
      manager
        .plugins
        .get(publisher_id)
        .expect("publisher active record")
        .lifecycle,
      Lifecycle::Active
    );
    assert_eq!(
      manager
        .plugins
        .get(receiver_id)
        .expect("consumer active record")
        .lifecycle,
      Lifecycle::Active
    );
  }
  let publisher = {
    let manager = lock_manager();
    manager
      .plugins
      .get(publisher_id)
      .expect("publisher record")
      .session
      .clone()
  };
  let consumer = {
    let manager = lock_manager();
    manager
      .plugins
      .get(receiver_id)
      .expect("consumer record")
      .session
      .clone()
  };
  // The generic host registry deliberately maps an unsupported provider
  // resolution to NOT_FOUND; the live DLLs still observe a denied endpoint.
  assert_eq!(query_messages(&publisher).1, AN_STATUS_NOT_FOUND);
  assert_eq!(query_messages(&consumer).1, AN_STATUS_NOT_FOUND);
  let publisher_status: unsafe extern "C" fn() -> i32 = {
    let manager = lock_manager();
    unsafe {
      fixture_export(
        manager.plugins.get(publisher_id).expect("publisher record"),
        PUBLISHER_STATUS_EXPORT
      )
    }
  };
  assert_eq!(unsafe { publisher_status() }, AN_STATUS_NOT_FOUND);
  let consumer_count: unsafe extern "C" fn() -> u64 = {
    let manager = lock_manager();
    unsafe {
      fixture_export(
        manager.plugins.get(receiver_id).expect("consumer record"),
        CONSUMER_COUNT_EXPORT
      )
    }
  };
  assert_eq!(unsafe { consumer_count() }, 0);
  let _ = service;
  println!("PLUGIN_MESSAGES_MISSING_GRANT_BODY_DONE publisher=active consumer=active endpoint=unsupported count=0");
}

#[cfg(feature = "host-test-seam")]
#[test]
fn real_normal_stop_retries_after_broker_state_lock_contention() {
  let _lock = TEST_LOCK.lock().unwrap();
  let directory = PathBuf::from(std::env::var(FIXTURE_ENV).expect("staged plugin-message fixture directory"));
  let (publisher_id, receiver_id) = fixture_ids();
  let config = fixture_config(&directory, publisher_id, receiver_id);
  let service = crate::plugins::loader::plugin_messages_service().unwrap_or_else(|| {
    let service = andromeda_common::plugin_messages::PluginMessagesService::new(crate::plugins::session_access());
    assert!(crate::plugins::loader::install_plugin_messages(service.clone()));
    service
  });
  assert!(crate::plugins::loader::install_plugin_message_policy(&config));
  reset_test_state();

  let loader_thread = std::thread::spawn(move || load_worker(directory));
  loader_thread.join().expect("plugin-message loader worker");
  let context = egui::Context::default();
  draw_lifecycle_frame(&context);
  draw_lifecycle_frame(&context);

  let publisher_status: unsafe extern "C" fn() -> i32 = {
    let manager = lock_manager();
    unsafe {
      fixture_export(
        manager.plugins.get(publisher_id).expect("publisher record"),
        PUBLISHER_STATUS_EXPORT
      )
    }
  };
  assert_eq!(
    unsafe { publisher_status() },
    AN_OK,
    "the cached DLL route must first enqueue successfully"
  );

  let (lock_ready, lock_acquired) = std::sync::mpsc::sync_channel(0);
  let (release_lock, release_requested) = std::sync::mpsc::sync_channel(0);
  let lock_service = service.clone();
  let lock_holder = std::thread::spawn(move || {
    lock_service.with_state_lock_for_host_test(|| {
      lock_ready.send(()).expect("broker lock waiter");
      release_requested.recv().expect("broker lock release");
    });
  });
  lock_acquired.recv().expect("broker state lock acquired");

  let record = lock_manager()
    .plugins
    .remove(publisher_id)
    .expect("publisher record for normal stop");
  let (stop_finished, stop_finished_rx) = std::sync::mpsc::sync_channel(1);
  let stop_thread = std::thread::spawn(move || {
    normal_stop(record);
    stop_finished.send(()).expect("normal stop completion receiver");
  });
  if stop_finished_rx.recv_timeout(Duration::from_secs(1)).is_err() {
    release_lock.send(()).expect("release broker state lock after timeout");
    lock_holder.join().expect("broker lock holder after timeout");
    stop_thread.join().expect("normal stop after timeout");
    panic!("normal_stop blocked while broker state lock was held");
  }
  stop_thread.join().expect("normal stop worker");
  let draining_session = {
    let manager = lock_manager();
    let record = manager.plugins.get(publisher_id).expect("draining publisher record");
    assert_eq!(record.lifecycle, Lifecycle::Draining);
    assert_eq!(record.stop_calls, 0);
    assert!(!record.session.message_closed.load(std::sync::atomic::Ordering::Acquire));
    assert!(
      !record.session.session_quiescent(),
      "an open broker binding is not quiescent"
    );
    record.session.clone()
  };
  release_lock.send(()).expect("release broker state lock");
  lock_holder.join().expect("broker lock holder");
  assert!(
    !draining_session
      .message_closed
      .load(std::sync::atomic::Ordering::Acquire)
  );

  draw_lifecycle_frame(&context);
  let (stop_calls, message_closed, stop_count, stop_status) = {
    let manager = lock_manager();
    let record = manager.plugins.get(publisher_id).expect("disabled publisher record");
    let stop_count: unsafe extern "C" fn() -> u64 = unsafe { fixture_export(record, PUBLISHER_STOP_COUNT_EXPORT) };
    let stop_status: unsafe extern "C" fn() -> i32 = unsafe { fixture_export(record, PUBLISHER_STOP_STATUS_EXPORT) };
    (
      record.stop_calls,
      record.session.message_closed.load(std::sync::atomic::Ordering::Acquire),
      unsafe { stop_count() },
      unsafe { stop_status() }
    )
  };
  let resident = installed_plugins()
    .into_iter()
    .find(|view| view.id == publisher_id)
    .is_some_and(|view| view.resident);
  assert_eq!(stop_calls, 1, "draining retry invokes native stop exactly once");
  assert!(message_closed, "draining retry acknowledges broker close before stop");
  assert_eq!(stop_count, 1, "fixture observes exactly one stop callback");
  assert_eq!(
    stop_status, AN_STATUS_REVOKED,
    "cached stop send is revoked after close"
  );
  assert!(resident, "failed-stop fixture remains resident");
  println!(
    "PLUGIN_MESSAGES_NORMAL_STOP_CONTENTION_BODY_DONE first_send=ok contention=draining stop_calls=0_then_1 message_closed=false_then_true cached_stop_send=revoked resident=1"
  );
}
