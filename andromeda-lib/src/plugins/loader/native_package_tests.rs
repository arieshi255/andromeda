//! Explicit controlled-DLL gate, separate from metadata/archive and mock callback tests.

use super::*;
use crate::plugins::packages::{ActiveEntry, ActiveMap, CatalogRelease, PackageStore};
use semver::Version;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, io::Write};

#[test]
#[ignore = "requires locally compiled plugin-package-fixtures DLLs; see docs/plugin-repositories.md"]
fn selected_package_loads_real_native_dll_and_its_private_dependency() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let fixtures =
    PathBuf::from(std::env::var("ANDROMEDA_PACKAGE_FIXTURE_DIR").expect("compiled local fixture directory"));
  let binary = fs::read(fixtures.join("package_fixture.dll")).expect("real Windows AMD64 plugin DLL");
  let support = fs::read(fixtures.join("package_support.dll")).expect("real private native dependency");
  let id = "andromeda.fixture.package";
  let repository = "https://fixture.invalid/repository.json";
  let manifest: PluginManifest = serde_json::from_value(serde_json::json!({
    "id": id, "version": "1.0.0", "binary": "bin/package_fixture.dll", "abi_major": ABI_MAJOR,
    "name": "Controlled native package", "logo": "assets/logo.png"
  }))
  .unwrap();
  let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
  let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
  for (path, bytes) in [
    ("plugin.json", serde_json::to_vec(&manifest).unwrap()),
    ("bin/package_fixture.dll", binary),
    ("bin/package_support.dll", support),
    ("assets/logo.png", super::super::presentation::TEST_PNG.to_vec())
  ] {
    zip.start_file(path, options).unwrap();
    zip.write_all(&bytes).unwrap();
  }
  let archive = zip.finish().unwrap().into_inner();
  let release = CatalogRelease {
    manifest,
    download_url: "https://fixture.invalid/package.zip".into(),
    sha256: format!("{:x}", Sha256::digest(&archive)),
    repository_url: repository.into()
  };
  // Use a fresh owned store; compiler inputs and logs stay outside this store.
  let nonce = std::time::SystemTime::now()
    .duration_since(std::time::UNIX_EPOCH)
    .unwrap()
    .as_nanos();
  let root = std::env::temp_dir().join(format!("andromeda-selected-package-{}-{nonce}", std::process::id()));
  fs::create_dir(&root).expect("fresh owned fixture store");
  let store = PackageStore::new(&root);
  let selection = ActiveMap::new(BTreeMap::from([(
    id.into(),
    ActiveEntry {
      version: Version::new(1, 0, 0),
      repository_url: repository.into()
    }
  )]))
  .unwrap();
  store
    .publish(
      vec![store.prepare_bytes(&release, &archive).unwrap()],
      &ActiveMap::default(),
      &selection
    )
    .unwrap();

  // A newer directory is deliberately invalid; selection must not discover or load it.
  fs::create_dir_all(root.join(id).join("9.0.0/bin")).unwrap();
  fs::write(
    root.join(id).join("9.0.0/plugin.json"),
    br#"{"id":"andromeda.fixture.package","version":"9.0.0","binary":"bin/package_fixture.dll","abi_major":1}"#
  )
  .unwrap();
  fs::write(
    root.join(id).join("9.0.0/bin/package_fixture.dll"),
    b"not a native module"
  )
  .unwrap();
  NATIVE_LOAD_ATTEMPTS.store(0, Ordering::SeqCst);
  load_worker(root.clone());
  assert_eq!(
    NATIVE_LOAD_ATTEMPTS.load(Ordering::SeqCst),
    1,
    "only selected DLL may be loaded"
  );
  let context = egui::Context::default();
  draw_real_frame(&context);
  {
    let manager = lock_manager();
    let record = manager
      .plugins
      .get(id)
      .expect("actual selected DLL reached the manager");
    assert_eq!(record.lifecycle, Lifecycle::Active);
    assert_eq!(record.frame_calls, 1);
    for (symbol, expected) in [
      (b"package_fixture_entries\0".as_slice(), 1),
      (b"package_fixture_starts\0".as_slice(), 1),
      (b"package_fixture_frames\0".as_slice(), 1),
      (b"package_fixture_stops\0".as_slice(), 0)
    ] {
      let count: unsafe extern "C" fn() -> u32 = unsafe { fixture_getter(record, symbol) };
      assert_eq!(unsafe { count() }, expected, "native fixture observable body");
    }
  }
  let view = installed_plugins().into_iter().find(|view| view.id == id).unwrap();
  assert_eq!(view.version.as_deref(), Some("1.0.0"));
  assert_eq!(view.repository_url.as_deref(), Some(repository));
  assert!(view.logo.is_some(), "logo resolves within the selected version");
  request_disable(id);
  draw_real_frame(&context);
  draw_real_frame(&context);
  let manager = lock_manager();
  let record = &manager.plugins[id];
  assert_eq!(record.lifecycle, Lifecycle::Disabled);
  assert_eq!(record.stop_calls, 1);
  assert_eq!(record.frame_calls, 1);
  let stops: unsafe extern "C" fn() -> u32 = unsafe { fixture_getter(record, b"package_fixture_stops\0") };
  assert_eq!(unsafe { stops() }, 1);
  println!(
    "NATIVE_PACKAGE_BODY_DONE: selected version, private DLL import, entry/start/frame/stop, logo and residency; store={}",
    root.display()
  );
  // DLLs intentionally remain resident. Preserve their owned test store as evidence.
}

fn hot_update_fixture_archive(manifest: &PluginManifest, binary: &[u8]) -> Vec<u8> {
  let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
  let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
  for (path, bytes) in [
    ("plugin.json", serde_json::to_vec(manifest).unwrap()),
    ("bin/package_hot_update_fixture.dll", binary.to_vec())
  ] {
    zip.start_file(path, options).unwrap();
    zip.write_all(&bytes).unwrap();
  }
  zip.finish().unwrap().into_inner()
}

#[test]
#[ignore = "requires locally compiled single-DLL hot-update fixture; see docs/plugin-repositories.md"]
fn managed_package_hot_update_loads_distinct_native_versions_and_callbacks() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let fixtures =
    PathBuf::from(std::env::var("ANDROMEDA_PACKAGE_FIXTURE_DIR").expect("compiled local fixture directory"));
  let binary = fs::read(fixtures.join("package_hot_update_fixture.dll"))
    .expect("real Windows AMD64 single-DLL hot-update fixture");
  let id = "andromeda.fixture.hot-update";
  let repository = "https://fixture.invalid/hot-update-repository.json";
  let binary_name = "bin/package_hot_update_fixture.dll";
  let manifest_v1: PluginManifest = serde_json::from_value(serde_json::json!({
    "id": id,
    "version": "1.0.0",
    "binary": binary_name,
    "abi_major": ABI_MAJOR,
    "hot_update": true,
    "name": "Controlled native hot-update fixture"
  }))
  .unwrap();
  let archive_v1 = hot_update_fixture_archive(&manifest_v1, &binary);
  let release_v1 = CatalogRelease {
    manifest: manifest_v1.clone(),
    download_url: "https://fixture.invalid/package-hot-update-1.0.0.zip".into(),
    sha256: format!("{:x}", Sha256::digest(&archive_v1)),
    repository_url: repository.into()
  };
  let nonce = std::time::SystemTime::now()
    .duration_since(std::time::UNIX_EPOCH)
    .unwrap()
    .as_nanos();
  let root = std::env::temp_dir().join(format!("andromeda-hot-update-package-{}-{nonce}", std::process::id()));
  fs::create_dir(&root).expect("fresh owned fixture store");
  let store = PackageStore::new(&root);
  let active_v1 = ActiveMap::new(BTreeMap::from([(
    id.into(),
    ActiveEntry {
      version: Version::new(1, 0, 0),
      repository_url: repository.into()
    }
  )]))
  .unwrap();
  store
    .publish(
      vec![store.prepare_bytes(&release_v1, &archive_v1).unwrap()],
      &ActiveMap::default(),
      &active_v1
    )
    .unwrap();

  NATIVE_LOAD_ATTEMPTS.store(0, Ordering::SeqCst);
  load_worker(root.clone());
  let context = egui::Context::default();
  draw_real_frame(&context);
  let (old_session_id, old_handle) = {
    let manager = lock_manager();
    let record = manager.plugins.get(id).expect("real v1 DLL reached the manager");
    assert_eq!(record.lifecycle, Lifecycle::Active);
    assert_eq!(record.version, Some(Version::new(1, 0, 0)));
    assert_eq!(record.frame_calls, 1);
    for (symbol, expected) in [
      (b"package_hot_update_entries\0".as_slice(), 1),
      (b"package_hot_update_starts\0".as_slice(), 1),
      (b"package_hot_update_frames\0".as_slice(), 1),
      (b"package_hot_update_stops\0".as_slice(), 0)
    ] {
      let count: unsafe extern "C" fn() -> u32 = unsafe { fixture_getter(record, symbol) };
      assert_eq!(unsafe { count() }, expected, "native v1 fixture observable body");
    }
    (record.session.id, record.module._handle)
  };

  let manifest_v2: PluginManifest = serde_json::from_value(serde_json::json!({
    "id": id,
    "version": "2.0.0",
    "binary": binary_name,
    "abi_major": ABI_MAJOR,
    "hot_update": true,
    "name": "Controlled native hot-update fixture"
  }))
  .unwrap();
  let archive_v2 = hot_update_fixture_archive(&manifest_v2, &binary);
  let release_v2 = CatalogRelease {
    manifest: manifest_v2,
    download_url: "https://fixture.invalid/package-hot-update-2.0.0.zip".into(),
    sha256: format!("{:x}", Sha256::digest(&archive_v2)),
    repository_url: repository.into()
  };
  let active_v2 = ActiveMap::new(BTreeMap::from([(
    id.into(),
    ActiveEntry {
      version: Version::new(2, 0, 0),
      repository_url: repository.into()
    }
  )]))
  .unwrap();
  store
    .publish(
      vec![store.prepare_bytes(&release_v2, &archive_v2).unwrap()],
      &active_v1,
      &active_v2
    )
    .unwrap();

  assert!(matches!(
    stage_installed_outcome(root.clone(), vec![id.to_string()]),
    StageInstalledOutcome::Queued
  ));
  let mut replaced = false;
  for _ in 0..200 {
    draw_real_frame(&context);
    {
      let manager = lock_manager();
      if manager.hot_updates.is_empty() &&
        manager.plugins.get(id).is_some_and(|record| {
          record.lifecycle == Lifecycle::Active && record.version == Some(Version::new(2, 0, 0))
        })
      {
        replaced = true;
        break;
      }
    }
    std::thread::sleep(std::time::Duration::from_millis(10));
  }
  assert!(replaced, "real hot-update transition did not complete");

  let manager = lock_manager();
  let record = manager.plugins.get(id).expect("real v2 DLL reached the manager");
  assert_eq!(record.lifecycle, Lifecycle::Active);
  assert_eq!(record.version, Some(Version::new(2, 0, 0)));
  assert_ne!(
    record.session.id, old_session_id,
    "hot update must create a fresh session"
  );
  assert_ne!(
    record.module._handle, old_handle,
    "v2 must have a distinct native HMODULE"
  );
  assert_eq!(
    manager.activation_sources[id].binary_path,
    fs::canonicalize(root.join(id).join("2.0.0").join(binary_name)).unwrap()
  );
  for (symbol, expected) in [
    (b"package_hot_update_entries\0".as_slice(), 1),
    (b"package_hot_update_starts\0".as_slice(), 1),
    (b"package_hot_update_stops\0".as_slice(), 0)
  ] {
    let count: unsafe extern "C" fn() -> u32 = unsafe { fixture_getter(record, symbol) };
    assert_eq!(unsafe { count() }, expected, "native v2 fixture observable body");
  }
  let frames: unsafe extern "C" fn() -> u32 = unsafe { fixture_getter(record, b"package_hot_update_frames\0") };
  assert!(unsafe { frames() } >= 1, "native v2 frame callback must execute");
  let old = manager
    .tombstones
    .iter()
    .find(|record| record.session.id == old_session_id)
    .expect("v1 remains resident as the stopped hot-update tombstone");
  let old_stops: unsafe extern "C" fn() -> u32 = unsafe { fixture_getter(old, b"package_hot_update_stops\0") };
  assert_eq!(
    unsafe { old_stops() },
    1,
    "real v1 stop callback must execute exactly once"
  );
  println!(
    "NATIVE_PACKAGE_HOT_UPDATE_DONE: v1/v2 LoadLibrary, entry/start/frame, real stop, fresh session and distinct HMODULE; store={}",
    root.display()
  );
}
