//! Optional manifest artwork is loaded on the discovery worker, never during drawing.

use std::{
  path::{Component, Path},
  sync::Arc
};
use windows::Win32::{
  Foundation::GENERIC_READ,
  Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppRGBA, IWICImagingFactory, WICBitmapDitherTypeNone,
    WICBitmapPaletteTypeCustom, WICDecodeMetadataCacheOnDemand
  },
  System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize}
};

use super::model::PluginManifest;
use crate::plugins::inventory::PluginLogo;

pub(super) fn game_support(manifest: &PluginManifest) -> String {
  let Some(games) = manifest.games.as_ref().filter(|games| !games.is_empty()) else {
    return if manifest.fingerprint.is_some() {
      "Game-specific build"
    } else {
      "Game independent"
    }
    .into();
  };
  let mut labels = Vec::new();
  for game in games {
    let name = game
      .name
      .as_deref()
      .filter(|name| !name.trim().is_empty())
      .or(game.id.as_deref())
      .unwrap_or("Any game adapter");
    let label = match game.version.as_deref() {
      Some(version) => format!("{name} ({version})"),
      None => name.to_string()
    };
    if !labels.contains(&label) {
      labels.push(label);
    }
  }
  labels.join(" · ")
}

pub(super) fn load_logo(root: &Path, relative: Option<&Path>) -> Option<Arc<PluginLogo>> {
  let relative = relative?;
  match read_logo(root, relative) {
    Ok(logo) => Some(Arc::new(logo)),
    Err(error) => {
      log::warn!(
        "[plugins] logo {} unavailable: {error}; using name initial",
        relative.display()
      );
      None
    }
  }
}

fn read_logo(root: &Path, relative: &Path) -> Result<PluginLogo, String> {
  if relative.as_os_str().is_empty() || relative.components().any(|part| !matches!(part, Component::Normal(_))) {
    return Err("logo must be a relative path within the plugin directory".into());
  }
  let root = root.canonicalize().map_err(|error| error.to_string())?;
  let path = root.join(relative).canonicalize().map_err(|error| error.to_string())?;
  if !path.starts_with(&root) {
    return Err("logo escapes plugin directory".into());
  }
  let metadata = path.metadata().map_err(|error| error.to_string())?;
  if !metadata.is_file() || metadata.len() > 4 * 1024 * 1024 {
    return Err("logo must be a file no larger than 4 MiB".into());
  }
  decode_logo(&path).map_err(|error| error.to_string())
}

struct ComApartment;
impl Drop for ComApartment {
  fn drop(&mut self) {
    unsafe { CoUninitialize() };
  }
}

fn decode_logo(path: &Path) -> windows_core::Result<PluginLogo> {
  use std::os::windows::ffi::OsStrExt;
  let filename = path.as_os_str().encode_wide().chain(Some(0)).collect::<Vec<_>>();
  // This function runs on the loader worker. The guard outlives every COM object
  // and balances both S_OK and S_FALSE initializations, including error paths.
  unsafe {
    CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
    let _apartment = ComApartment;
    let factory: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
    let decoder = factory.CreateDecoderFromFilename(
      windows_core::PCWSTR(filename.as_ptr()),
      None,
      GENERIC_READ,
      WICDecodeMetadataCacheOnDemand
    )?;
    let frame = decoder.GetFrame(0)?;
    let (mut width, mut height) = (0, 0);
    frame.GetSize(&mut width, &mut height)?;
    if width == 0 || height == 0 || width > 512 || height > 512 {
      return Err(windows_core::Error::new(
        windows::Win32::Foundation::E_INVALIDARG,
        "logo dimensions must be 1–512 pixels"
      ));
    }
    let converter = factory.CreateFormatConverter()?;
    converter.Initialize(
      &frame,
      &GUID_WICPixelFormat32bppRGBA,
      WICBitmapDitherTypeNone,
      None,
      0.0,
      WICBitmapPaletteTypeCustom
    )?;
    let mut rgba = vec![0; width as usize * height as usize * 4];
    converter.CopyPixels(std::ptr::null(), width * 4, &mut rgba)?;
    Ok(PluginLogo {
      size: [width as usize, height as usize],
      rgba
    })
  }
}

#[cfg(test)]
pub(super) const TEST_PNG: &[u8] = &[
  137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 2, 0, 0, 0, 1, 8, 6, 0, 0, 0, 244, 34, 127,
  138, 0, 0, 0, 17, 73, 68, 65, 84, 120, 156, 99, 188, 19, 32, 215, 192, 192, 192, 192, 0, 0, 12, 86, 1, 204, 87, 142,
  33, 156, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130
];

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn logo_decodes_png_alpha_and_rejects_missing_corrupt_or_external_files() {
    let root = std::env::temp_dir().join(format!("andromeda-logo-{}", std::process::id()));
    std::fs::create_dir_all(root.join("assets")).unwrap();
    std::fs::write(root.join("assets/logo.png"), TEST_PNG).unwrap();
    let logo = load_logo(&root, Some(Path::new("assets/logo.png"))).expect("real WIC PNG decoding");
    assert_eq!(logo.size, [2, 1]);
    assert_eq!(logo.rgba, [220, 80, 30, 128, 220, 80, 30, 128]);
    assert!(load_logo(&root, None).is_none());
    for path in ["missing.png", "../logo.png", "C:\\external.png"] {
      assert!(load_logo(&root, Some(Path::new(path))).is_none());
    }
    std::fs::write(root.join("corrupt.png"), b"not an image").unwrap();
    assert!(load_logo(&root, Some(Path::new("corrupt.png"))).is_none());
    std::fs::write(root.join("huge.png"), vec![0; 4 * 1024 * 1024 + 1]).unwrap();
    assert!(load_logo(&root, Some(Path::new("huge.png"))).is_none());
    // A valid uncompressed BMP wider than the decoded-pixel budget.
    let mut bmp = vec![0u8; 54 + 1540];
    bmp[0..2].copy_from_slice(b"BM");
    bmp[2..6].copy_from_slice(&1594u32.to_le_bytes());
    bmp[10..14].copy_from_slice(&54u32.to_le_bytes());
    bmp[14..18].copy_from_slice(&40u32.to_le_bytes());
    bmp[18..22].copy_from_slice(&513u32.to_le_bytes());
    bmp[22..26].copy_from_slice(&1u32.to_le_bytes());
    bmp[26..28].copy_from_slice(&1u16.to_le_bytes());
    bmp[28..30].copy_from_slice(&24u16.to_le_bytes());
    std::fs::write(root.join("wide.bmp"), bmp).unwrap();
    let error = decode_logo(&root.join("wide.bmp")).unwrap_err();
    assert_eq!(error.code(), windows::Win32::Foundation::E_INVALIDARG);
    std::fs::remove_dir_all(root).unwrap();
  }

  #[test]
  fn game_labels_follow_constraints_without_inventing_support() {
    let mut manifest: PluginManifest =
      serde_json::from_str(r#"{"id":"sample","binary":"sample.dll","abi_major":1}"#).unwrap();
    assert_eq!(game_support(&manifest), "Game independent");
    manifest.games = Some(vec![]);
    assert_eq!(game_support(&manifest), "Game independent");
    manifest.fingerprint = Some("build".into());
    assert_eq!(game_support(&manifest), "Game-specific build");
    manifest.games = Some(
      serde_json::from_str(
        r#"[
      {"id":"game.alpha","name":"Alpha","version":"1.2"},
      {"id":"game.beta"}, {"id":"game.beta"}
    ]"#
      )
      .unwrap()
    );
    assert_eq!(game_support(&manifest), "Alpha (1.2) · game.beta");
  }
}
