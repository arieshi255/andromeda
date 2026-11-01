//! Real normal-host loading and command dispatch for the Rust SDK example.
use super::*;
use andromeda_common::commands::CommandDispatchOutcome;

#[cfg(windows)]
#[test]
fn normal_host_rust_sdk_command_registration_dispatches_on_native_thread() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let directory = std::env::var("ANDROMEDA_RUST_COMMAND_PLUGIN_DIR")
    .expect("ANDROMEDA_RUST_COMMAND_PLUGIN_DIR must point to a staged Rust SDK plugin");
  let commands = super::commands_tests::install();

  let loader_thread = std::thread::spawn(move || load_worker(PathBuf::from(directory)));
  loader_thread
    .join()
    .expect("plugin loader worker test thread must finish");

  let context = egui::Context::default();
  draw_lifecycle_frame(&context);
  let (initial_frames, initial_observations) = {
    let manager = lock_manager();
    let record = manager
      .plugins
      .get("andromeda.example.rust")
      .expect("staged Rust SDK plugin record");
    assert_eq!(
      record.lifecycle,
      Lifecycle::Active,
      "Rust SDK plugin should start on the normal host"
    );
    assert!(
      record.frame_calls > 0,
      "active plugin should make visible frame progress"
    );
    let observations: unsafe extern "C" fn() -> u64 =
      unsafe { fixture_getter(record, b"andromeda_rust_command_observations\0") };
    (record.frame_calls, unsafe { observations() })
  };
  assert_eq!(
    initial_observations, 0,
    "command has not been dispatched before the native-thread probe"
  );

  let native_commands = commands.clone();
  let native_dispatch = std::thread::spawn(move || {
    let thread = std::thread::current().id();
    (thread, native_commands.dispatch("rust-open", "from-native-thread"))
  })
  .join()
  .expect("native command dispatch thread must finish");
  assert_ne!(
    native_dispatch.0,
    lifecycle_render_thread_id(),
    "dispatch must not run on the lifecycle render thread"
  );
  assert_eq!(native_dispatch.1, CommandDispatchOutcome::Consumed);

  let dispatched_observations = {
    let manager = lock_manager();
    let record = manager.plugins.get("andromeda.example.rust").unwrap();
    let observations: unsafe extern "C" fn() -> u64 =
      unsafe { fixture_getter(record, b"andromeda_rust_command_observations\0") };
    unsafe { observations() }
  };
  assert_eq!(
    dispatched_observations, 1,
    "exported Rust SDK callback counter increments"
  );

  draw_lifecycle_frame(&context);
  {
    let manager = lock_manager();
    let record = manager.plugins.get("andromeda.example.rust").unwrap();
    assert_eq!(record.lifecycle, Lifecycle::Active);
    assert!(
      record.frame_calls > initial_frames,
      "command request is observed by a later visible frame"
    );
  }

  request_disable("andromeda.example.rust");
  draw_lifecycle_frame(&context);
  let (stops, stopped_observations) = {
    let manager = lock_manager();
    let record = manager.plugins.get("andromeda.example.rust").unwrap();
    let observations: unsafe extern "C" fn() -> u64 =
      unsafe { fixture_getter(record, b"andromeda_rust_command_observations\0") };
    (record.stop_calls, unsafe { observations() })
  };
  let disabled_view = installed_plugins()
    .into_iter()
    .find(|view| view.id == "andromeda.example.rust")
    .expect("disabled inventory row");
  let resident = disabled_view.resident;
  assert_eq!(stops, 1, "normal disable calls stop exactly once");
  assert_eq!(disabled_view.state, PluginState::Unloaded);
  assert!(resident, "disabled native plugin remains resident");
  assert_eq!(stopped_observations, 1);

  let post_stop_commands = commands.clone();
  let post_stop = std::thread::spawn(move || post_stop_commands.dispatch("rust-open", "after-stop"))
    .join()
    .expect("post-stop command dispatch thread must finish");
  assert_eq!(post_stop, CommandDispatchOutcome::Unhandled);
  let final_observations = {
    let manager = lock_manager();
    let record = manager.plugins.get("andromeda.example.rust").unwrap();
    let observations: unsafe extern "C" fn() -> u64 =
      unsafe { fixture_getter(record, b"andromeda_rust_command_observations\0") };
    unsafe { observations() }
  };
  assert_eq!(
    final_observations, stopped_observations,
    "post-stop dispatch cannot invoke the resident plugin"
  );

  println!(
    "RUST_COMMAND_PLUGIN_HOST_BODY_DONE other_engine=verified loaded=real_loader registered=static dispatched=native_thread consumed=1 visible_frame=advanced stopped=once resident=1 post_stop=unhandled"
  );
  reset_test_state();
}
