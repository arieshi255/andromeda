use super::*;

#[test]
fn hot_update_replaces_two_opted_in_versions_on_render_owner() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let id = "mock.hot-update";
  let root = std::env::temp_dir().join(format!(
    "andromeda-hot-update-{}",
    NEXT_SESSION_ID.load(Ordering::Relaxed)
  ));
  let version_root = root.join(id).join("2.0.0");
  fs::create_dir_all(version_root.join("bin")).unwrap();
  let mut pe = vec![0u8; 0x5a];
  pe[0..2].copy_from_slice(b"MZ");
  pe[0x3c..0x40].copy_from_slice(&0x40u32.to_le_bytes());
  pe[0x40..0x44].copy_from_slice(&0x0000_4550u32.to_le_bytes());
  pe[0x44..0x46].copy_from_slice(&0x8664u16.to_le_bytes());
  pe[0x58..0x5a].copy_from_slice(&0x20bu16.to_le_bytes());
  let old_version_root = root.join(id).join("1.0.0");
  fs::create_dir_all(old_version_root.join("bin")).unwrap();
  fs::write(version_root.join("bin/plugin.dll"), pe.clone()).unwrap();
  fs::write(old_version_root.join("bin/plugin.dll"), pe).unwrap();
  let mut selected_manifest = mock_candidate(id, 0).manifest;
  selected_manifest.version = Some(semver::Version::new(2, 0, 0));
  selected_manifest.binary = PathBuf::from("bin/plugin.dll");
  selected_manifest.hot_update = true;
  fs::write(
    version_root.join("plugin.json"),
    serde_json::to_vec(&selected_manifest).unwrap()
  )
  .unwrap();
  fs::write(
    version_root.join(".installed.json"),
    serde_json::to_vec(&crate::plugins::packages::InstallReceipt {
      id: id.to_string(),
      version: semver::Version::new(2, 0, 0),
      sha256: "0".repeat(64),
      size: 0,
      download_url: "https://fixture.invalid/plugin.zip".to_string(),
      repository_url: "https://fixture.invalid/repository.json".to_string()
    })
    .unwrap()
  )
  .unwrap();
  let active = crate::plugins::packages::ActiveMap::new(std::collections::BTreeMap::from([(
    id.to_string(),
    crate::plugins::packages::ActiveEntry {
      version: semver::Version::new(2, 0, 0),
      repository_url: "https://fixture.invalid/repository.json".to_string()
    }
  )]))
  .unwrap();
  fs::write(root.join("active.json"), serde_json::to_vec(&active).unwrap()).unwrap();
  let mut candidate = mock_candidate(id, 0xa1);
  candidate.manifest.version = Some(semver::Version::new(1, 0, 0));
  candidate.manifest.hot_update = true;
  candidate.version = candidate.manifest.version.clone();
  let old_session = candidate.session.clone();
  lock_manager().activation_sources.insert(
    id.to_string(),
    ActivationSource {
      manifest: candidate.manifest.clone(),
      manifest_path: old_version_root.join("plugin.json"),
      binary_path: old_version_root.join("bin/plugin.dll"),
      managed: true
    }
  );
  lock_manager().pending.push_back(candidate);
  let context = egui::Context::default();
  draw_real_frame(&context);
  let old_id = lock_manager().plugins[id].session.id;
  assert!(matches!(
    stage_installed_outcome(root.clone(), vec![id.to_string()]),
    StageInstalledOutcome::Queued
  ));
  inject_hot_update_module_for_test(
    id,
    LoadedModule {
      _handle: 0xa2,
      entry: EntryAddress(mock_entry as *const () as usize)
    }
  );
  draw_real_frame(&context);
  let source = lock_manager().hot_updates[id].request.source.clone();
  assert!(selected_source_current(&root, &source));
  draw_real_frame(&context);
  let (lifecycle, version, module_handle, session_id) = {
    let manager = lock_manager();
    let record = &manager.plugins[id];
    (
      record.lifecycle,
      record.version.clone(),
      record.module._handle,
      record.session.id
    )
  };
  assert_eq!(lifecycle, Lifecycle::Active);
  assert_eq!(version, Some(semver::Version::new(2, 0, 0)));
  assert_eq!(module_handle, 0xa2);
  assert_ne!(session_id, old_id);
  assert!(old_session.is_revoked());
  assert!(old_session.session_quiescent());
  assert_eq!(MOCK_STOPS.load(Ordering::Relaxed), 1);
  let manager = lock_manager();
  assert_eq!(manager.tombstones.len(), 1);
  assert_eq!(manager.tombstones[0].session.id, old_id);
  assert_eq!(manager.tombstones[0].module._handle, 0xa1);
  let _ = fs::remove_dir_all(root);
}

#[test]
fn hot_update_refuses_active_or_pending_dependents() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let id = "mock.hot-update-negative";
  let mut candidate = mock_candidate(id, 0xb1);
  candidate.manifest.version = Some(semver::Version::new(1, 0, 0));
  candidate.manifest.hot_update = true;
  candidate.version = candidate.manifest.version.clone();
  lock_manager().activation_sources.insert(
    id.to_string(),
    ActivationSource {
      manifest: candidate.manifest.clone(),
      manifest_path: PathBuf::from("old/plugin.json"),
      binary_path: PathBuf::from("old/plugin.dll"),
      managed: true
    }
  );
  lock_manager().pending.push_back(candidate);
  let context = egui::Context::default();
  draw_real_frame(&context);
  let mut dependent = mock_candidate("mock.hot-update-dependent", 0xb2);
  dependent
    .manifest
    .dependencies
    .insert(id.to_string(), semver::VersionReq::parse("^1.0").unwrap());
  dependent.dependencies = dependent.manifest.dependencies.clone();
  lock_manager().pending.push_back(dependent);
  let source = ActivationSource {
    manifest: PluginManifest {
      version: Some(semver::Version::new(2, 0, 0)),
      binary: PathBuf::from("plugin.dll"),
      hot_update: true,
      ..lock_manager().activation_sources[id].manifest.clone()
    },
    manifest_path: PathBuf::from("new/plugin.json"),
    binary_path: PathBuf::from("new/plugin.dll"),
    managed: true
  };
  assert!(matches!(
    queue_hot_update(id, source, PathBuf::from(".")),
    HotUpdateAdmission::RestartRequired
  ));
  assert!(lock_manager().plugins[id].restart_required);
  assert!(lock_manager().hot_updates.is_empty());
}

#[test]
fn hot_update_rejects_companion_dll_packages() {
  let root = std::env::temp_dir().join(format!(
    "andromeda-hot-update-companion-{}",
    NEXT_SESSION_ID.load(Ordering::Relaxed)
  ));
  fs::create_dir_all(root.join("bin")).unwrap();
  fs::write(root.join("bin/plugin.dll"), b"primary").unwrap();
  fs::write(root.join("bin/private_support.dll"), b"companion").unwrap();
  let source = ActivationSource {
    manifest: mock_candidate("mock.hot-update-companion", 0).manifest,
    manifest_path: root.join("plugin.json"),
    binary_path: root.join("bin/plugin.dll"),
    managed: true
  };
  assert!(has_companion_private_dll(&source));
  let _ = fs::remove_dir_all(root);
}

#[test]
fn hot_update_selection_invalidation_fails_closed_before_stop() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let id = "mock.hot-update-selection-race";
  let root = std::env::temp_dir().join(format!(
    "andromeda-hot-update-race-{}",
    NEXT_SESSION_ID.load(Ordering::Relaxed)
  ));
  fs::create_dir_all(root.join("old")).unwrap();
  fs::create_dir_all(root.join("new")).unwrap();
  fs::write(root.join("old/plugin.dll"), b"old").unwrap();
  fs::write(root.join("new/plugin.dll"), b"new").unwrap();
  let mut candidate = mock_candidate(id, 0xc1);
  candidate.manifest.version = Some(semver::Version::new(1, 0, 0));
  candidate.manifest.hot_update = true;
  candidate.version = candidate.manifest.version.clone();
  lock_manager().activation_sources.insert(
    id.to_string(),
    ActivationSource {
      manifest: candidate.manifest.clone(),
      manifest_path: root.join("old/plugin.json"),
      binary_path: root.join("old/plugin.dll"),
      managed: true
    }
  );
  lock_manager().pending.push_back(candidate);
  let context = egui::Context::default();
  draw_real_frame(&context);
  let old_session = lock_manager().plugins[id].session.id;
  let source = ActivationSource {
    manifest: PluginManifest {
      version: Some(semver::Version::new(2, 0, 0)),
      binary: PathBuf::from("plugin.dll"),
      hot_update: true,
      ..lock_manager().activation_sources[id].manifest.clone()
    },
    manifest_path: root.join("new/plugin.json"),
    binary_path: root.join("new/plugin.dll"),
    managed: true
  };
  assert!(matches!(
    queue_hot_update(id, source, PathBuf::from(".")),
    HotUpdateAdmission::Queued
  ));
  lock_manager().hot_updates.get_mut(id).unwrap().selection_invalid = true;
  draw_real_frame(&context);
  let manager = lock_manager();
  let record = &manager.plugins[id];
  assert_eq!(record.session.id, old_session);
  assert!(record.restart_required);
  assert!(manager.hot_updates.is_empty());
  let _ = fs::remove_dir_all(root);
}
