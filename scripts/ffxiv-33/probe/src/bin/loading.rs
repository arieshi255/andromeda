//! Read-only capture of the eight texture paths selected by 3.3 OpenLoading.
use ironworks::{ffxiv::FsResource, sqpack::SqPack, Ironworks};
use std::{env, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let args: Vec<_> = env::args_os().skip(1).collect();
  if args.len() != 2 {
    return Err("usage: loading INSTALL_ROOT FRESH_OUTPUT_DIR".into());
  }
  let game = PathBuf::from(&args[0]).canonicalize()?;
  let requested = PathBuf::from(&args[1]);
  let output = requested
    .parent()
    .ok_or("output parent required")?
    .canonicalize()?
    .join(requested.file_name().ok_or("output name required")?);
  if output.starts_with(&game) {
    return Err("output must be outside the read-only game root".into());
  }
  let mut ironworks = Ironworks::new();
  ironworks.add_resource(SqPack::new(FsResource::at(&game)));
  let version = ironworks.version("exd/root.exl")?;
  if version.trim() != "2016.07.05.0000.0001" {
    return Err(format!("unexpected archive revision: {version:?}").into());
  }
  fs::create_dir(&output)?;
  println!("LOADING_TEXTURE_BODY_ENTERED archive={version:?}");
  for index in 0..8 {
    let suffix = if index == 0 { String::new() } else { format!("{index:02}") };
    let name = format!("-nowloading_base{suffix}.tex");
    let path = format!("common/graphics/texture/{name}");
    let bytes: Vec<u8> = ironworks.file(&path)?;
    if bytes.len() < 80 {
      return Err(format!("truncated texture: {path}").into());
    }
    fs::write(output.join(name), &bytes)?;
    println!(
      "index={index} path={path} bytes={} header={:02x?}",
      bytes.len(),
      &bytes[..16]
    );
  }
  println!("LOADING_TEXTURE_BODY_DONE resources=8 scope=offline-resource-existence");
  Ok(())
}
