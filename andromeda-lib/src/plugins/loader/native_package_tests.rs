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
  // Wine's Z:\tmp mapping is a reparse path, which the managed store correctly
  // rejects. Use a fresh native Windows temp directory for installation, while
  // the compiler inputs and logs stay under /tmp/opencode on the Linux host.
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
