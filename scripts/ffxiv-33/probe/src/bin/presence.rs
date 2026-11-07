//! Read-only physical sheet evidence for the recovered 3.3 presence family.
//! This does not assign semantic field names or authorize a runtime schema.
use std::{collections::HashSet, env, fs, path::PathBuf};

use ironworks::{
  excel::{Excel, Mapper as _},
  ffxiv::{FsResource, Mapper},
  file::exh::ExcelHeader,
  sqpack::SqPack,
  Ironworks
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let args: Vec<_> = env::args_os().skip(1).collect();
  if !(3..=18).contains(&args.len()) {
    return Err("usage: presence INSTALL_ROOT FRESH_OUTPUT_DIR Sheet:Row [Sheet:Row ...] (max 16 rows)".into());
  }
  let game = PathBuf::from(&args[0]).canonicalize()?;
  let requested_output = PathBuf::from(&args[1]);
  let output = requested_output
    .parent()
    .ok_or("output requires an existing parent")?
    .canonicalize()?
    .join(requested_output.file_name().ok_or("output requires a directory name")?);
  if output.starts_with(&game) {
    return Err("output must be outside the read-only game root".into());
  }
  let mut requests = Vec::new();
  for arg in &args[2..] {
    let (sheet, row) = arg
      .to_str()
      .ok_or("request must be UTF-8")?
      .split_once(':')
      .ok_or("expected Sheet:Row")?;
    if ![
      "TerritoryType",
      "PlaceName",
      "ClassJob",
      "OnlineStatus",
      "World",
      "WorldDCGroupType",
      "LogMessage",
      "Permission"
    ]
    .contains(&sheet)
    {
      return Err(format!("sheet outside presence scope: {sheet}").into());
    }
    requests.push((sheet, row.parse::<u32>()?));
  }

  let mut ironworks = Ironworks::new();
  ironworks.add_resource(SqPack::new(FsResource::at(&game)));
  let version = ironworks.version("exd/root.exl")?;
  if version.trim() != "2016.07.05.0000.0001" {
    return Err(format!("unexpected archive revision: {version:?}").into());
  }
  fs::create_dir(&output)?;
  println!("PRESENCE_SHEETS_BODY_ENTERED archive={version:?}");
  let root: Vec<u8> = ironworks.file("exd/root.exl")?;
  fs::write(output.join("root.exl"), &root)?;
  println!("resource=exd/root.exl bytes={}", root.len());
  let mapper = Mapper::new();
  let mut exported = HashSet::new();
  for (sheet_name, row_id) in requests {
    let exh_path = mapper.exh(sheet_name);
    let header: ExcelHeader = ironworks.file(&exh_path)?;
    let language = if header.languages().contains(&2) {
      2
    } else if header.languages().contains(&0) {
      0
    } else {
      return Err(format!("{sheet_name}: English or neutral language required").into());
    };
    let page = header
      .pages()
      .iter()
      .find(|page| {
        row_id
          .checked_sub(page.start_id())
          .is_some_and(|offset| offset < page.row_count())
      })
      .ok_or_else(|| format!("{sheet_name}: row {row_id} outside EXH page ranges"))?;
    let exd_path = mapper.exd(sheet_name, page.start_id(), language);
    for resource in [&exh_path, &exd_path] {
      if exported.insert(resource.clone()) {
        let bytes: Vec<u8> = ironworks.file(resource)?;
        let name = resource.strip_prefix("exd/").ok_or("unexpected mapper path")?;
        if name.contains('/') || name.contains('\\') {
          return Err("unexpected resource filename".into());
        }
        fs::write(output.join(name), &bytes)?;
        println!("resource={resource} bytes={}", bytes.len());
      }
    }
    println!(
      "sheet={sheet_name} row={row_id} language={language} fixed_size={} kind={:?}",
      header.row_size(),
      header.kind()
    );
    let excel = Excel::with().language(language).build(&ironworks, Mapper::new());
    let sheet = excel.sheet(sheet_name)?;
    let row = sheet.row(row_id)?;
    for (ordinal, column) in header.columns().iter().enumerate() {
      println!(
        "  column={ordinal} offset={} kind={:?} value={:?}",
        column.offset(),
        column.kind(),
        row.field(ordinal)?
      );
    }
  }
  println!(
    "PRESENCE_SHEETS_BODY_DONE resources={} scope=offline-physical-schema",
    exported.len()
  );
  Ok(())
}
