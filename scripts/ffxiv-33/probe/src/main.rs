//! Read-only, bounded inspection of the installed FFXIV 3.3 Addon sheet.
//!
//! The EXH is parsed first so that row probing is driven by genuine page
//! definitions rather than by an assumed row zero or an open-ended scan.

use std::{
  env,
  fs::{self, OpenOptions},
  io::Write,
  path::{Path, PathBuf},
  process::ExitCode
};

use ironworks::{
  excel::{Excel, Field, Mapper as _},
  ffxiv::{FsResource, Mapper},
  file::{exh::ColumnKind, exh::ExcelHeader},
  sqpack::SqPack,
  Error, ErrorValue, Ironworks
};

const ENGLISH: u8 = 2;
const EXPECTED_GAME_MARKER: &str = "2016.07.05.0000.0001";
const OUTPUT_FORMAT: &str = "ffxiv-33-addon-exh-probe-v1";
const RAW_EXTRACTION_METHOD: &str =
  "direct EXDF parse: row definition -> row payload -> big-endian String offset -> NUL-terminated bytes";
// A corrupt or unexpectedly large page must not turn this evidence probe into
// a broad data scan. The limit is deliberately independent of EXH row_count.
const MAX_ROWS_TO_PROBE: u64 = 65_536;

#[derive(Debug)]
struct ProbeFailure(String);

#[derive(Debug)]
struct RawEvidence {
  row_definition_offset: usize,
  row_data_offset: usize,
  structured_row_offset: usize,
  row_data_size: u32,
  row_count: u16,
  string_offset: u32,
  string_data_offset: usize,
  field_bytes_hex: String,
  string_bytes_hex: String
}

#[derive(Debug)]
struct ProbeOutput {
  game_root: String,
  archive_version: String,
  exh_path: String,
  exd_path: String,
  languages: Vec<u8>,
  row_size: u16,
  row_kind: String,
  page_start_id: u32,
  page_row_count: u32,
  rows_examined: u64,
  columns: Vec<(usize, String, u16)>,
  row_id: u32,
  text: String,
  raw: RawEvidence
}

impl std::fmt::Display for ProbeFailure {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    formatter.write_str(&self.0)
  }
}

impl std::error::Error for ProbeFailure {}

fn failure(message: impl Into<String>) -> ProbeFailure {
  ProbeFailure(message.into())
}

fn main() -> ExitCode {
  match run() {
    Ok(()) => ExitCode::SUCCESS,
    Err(error) => {
      eprintln!("ffxiv-33 Addon probe: {error}");
      ExitCode::FAILURE
    }
  }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
  let options = parse_options()?;
  let game_root = options
    .game_root
    .ok_or_else(|| failure("missing required --game-root <path>"))?;
  if !game_root.is_dir() {
    return Err(failure(format!("--game-root is not a directory: {}", game_root.display())).into());
  }

  // FsResource only opens files for reading. No path below the supplied game
  // root is created, renamed, or written by this program.
  let resource = FsResource::at(&game_root);
  let mut ironworks = Ironworks::new();
  ironworks.add_resource(SqPack::new(resource));

  let archive_version = ironworks
    .version("exd/root.exl")
    .map_err(|error| failure(format!("cannot read SqPack version provenance: {error:?}")))?;
  let archive_version = archive_version.trim_end().to_owned();
  validate_marker(&archive_version)?;

  let mapper = Mapper::new();
  let exh_path = mapper.exh("Addon");
  let header: ExcelHeader = ironworks
    .file(&exh_path)
    .map_err(|error| failure(format!("cannot read/parse {exh_path}: {error:?}")))?;
  validate_header(&header)?;

  let excel = Excel::with().language(ENGLISH).build(&ironworks, Mapper::new());
  let sheet = excel
    .sheet("Addon")
    .map_err(|error| failure(format!("Addon sheet is unavailable: {error:?}")))?;

  let mut rows_examined = 0_u64;
  let mut found = None;
  let mut found_page = None;

  'pages: for page in header.pages() {
    let end = page
      .start_id()
      .checked_add(page.row_count())
      .ok_or_else(|| failure("EXH page ID range overflows u32"))?;

    for row_id in page.start_id()..end {
      if rows_examined == MAX_ROWS_TO_PROBE {
        break 'pages;
      }
      rows_examined += 1;

      let row = match sheet.row(row_id) {
        Ok(row) => row,
        Err(Error::NotFound(ErrorValue::Row { .. })) => continue,
        Err(error) => return Err(failure(format!("malformed/unreadable Addon row {row_id}: {error:?}")).into())
      };

      let field = row
        .field(0)
        .map_err(|error| failure(format!("cannot decode Addon row {row_id}: {error:?}")))?;
      let text = match field {
        Field::String(value) => value.to_string(),
        other => return Err(failure(format!("Addon column ordinal 0 decoded as {other:?}, not String")).into())
      };

      if !text.trim().is_empty() {
        found = Some((row_id, text));
        found_page = Some((page.start_id(), page.row_count()));
        break 'pages;
      }
    }
  }

  let (row_id, text) = found.ok_or_else(|| {
    failure(format!(
      "no positive nonempty English Addon row within {rows_examined} metadata-bounded candidates"
    ))
  })?;
  let (page_start, page_count) = found_page.expect("positive row always has a page");
  let exd_path = mapper.exd("Addon", page_start, ENGLISH);
  let raw = direct_raw_verification(&ironworks, &exd_path, row_id, header.row_size(), &text)?;

  let mut languages = header.languages().iter().copied().collect::<Vec<_>>();
  languages.sort_unstable();
  let columns = header
    .columns()
    .iter()
    .enumerate()
    .map(|(ordinal, column)| (ordinal, format!("{:?}", column.kind()), column.offset()))
    .collect::<Vec<_>>();
  let output = ProbeOutput {
    game_root: game_root.display().to_string(),
    archive_version,
    exh_path: exh_path.clone(),
    exd_path: exd_path.clone(),
    languages,
    row_size: header.row_size(),
    row_kind: format!("{:?}", header.kind()),
    page_start_id: page_start,
    page_row_count: page_count,
    rows_examined,
    columns,
    row_id,
    text,
    raw
  };

  print_human(&output);
  if let Some(output_path) = options.output {
    write_json(&output_path, &output, &game_root)?;
    println!("json_output={}", output_path.display());
  }
  if let Some(dump_path) = options.dump_resources {
    let exh_bytes: Vec<u8> = ironworks
      .file(&exh_path)
      .map_err(|error| failure(format!("cannot read raw {exh_path} for export: {error:?}")))?;
    let exd_bytes: Vec<u8> = ironworks
      .file(&exd_path)
      .map_err(|error| failure(format!("cannot read raw {exd_path} for export: {error:?}")))?;
    dump_resources(&dump_path, &game_root, &exh_path, &exh_bytes, &exd_path, &exd_bytes)?;
    println!("resource_dump_dir={}", dump_path.display());
  }
  Ok(())
}

fn print_human(output: &ProbeOutput) {
  println!("game_root={}", output.game_root);
  println!("archive_repository=ffxiv");
  println!("archive_category=exd");
  println!("archive_version={}", output.archive_version);
  println!("exh_path={}", output.exh_path);
  println!("exd_path={}", output.exd_path);
  println!("sheet=Addon");
  println!("row_size={}", output.row_size);
  println!("row_kind={}", output.row_kind);
  println!("page_start_id={}", output.page_start_id);
  println!("page_row_count={}", output.page_row_count);
  println!("rows_examined={}", output.rows_examined);
  for (ordinal, kind, offset) in &output.columns {
    println!("column_ordinal={ordinal} kind={kind} offset={offset}");
  }
  println!("positive_row_id={}", output.row_id);
  println!("positive_english_addon={:?}", output.text);
  println!("verification_scope=offline physical EXH/EXD probe; not a generated accessor test");
  println!("raw_field_hex={}", output.raw.field_bytes_hex);
  println!("raw_extraction_method={RAW_EXTRACTION_METHOD}");
  println!("raw_row_definition_offset={}", output.raw.row_definition_offset);
  println!("raw_row_data_offset={}", output.raw.row_data_offset);
  println!("raw_string_data_offset={}", output.raw.string_data_offset);
  println!("raw_string_bytes_hex={}", output.raw.string_bytes_hex);
}

struct Options {
  game_root: Option<PathBuf>,
  output: Option<PathBuf>,
  dump_resources: Option<PathBuf>
}

fn parse_options() -> Result<Options, ProbeFailure> {
  let mut arguments = env::args_os().skip(1);
  let mut game_root = None;
  let mut output = None;
  let mut dump_resources = None;

  while let Some(argument) = arguments.next() {
    if argument == "--game-root" {
      let value = arguments.next().ok_or_else(|| failure("--game-root requires a path"))?;
      game_root = Some(PathBuf::from(value));
    } else if argument == "--output" {
      let value = arguments.next().ok_or_else(|| failure("--output requires a path"))?;
      output = Some(PathBuf::from(value));
    } else if argument == "--dump-resources" {
      let value = arguments
        .next()
        .ok_or_else(|| failure("--dump-resources requires a fresh directory path"))?;
      dump_resources = Some(PathBuf::from(value));
    } else if argument == "--help" || argument == "-h" {
      println!(
        "usage: ffxiv-33-addon-probe --game-root <read-only FFXIV install> [--output <fresh-json>] [--dump-resources <fresh-dir>]"
      );
      return Err(failure("help requested"));
    } else {
      return Err(failure(format!("unexpected argument: {}", argument.to_string_lossy())));
    }
  }

  Ok(Options {
    game_root,
    output,
    dump_resources
  })
}

fn validate_marker(version: &str) -> Result<(), ProbeFailure> {
  if version != EXPECTED_GAME_MARKER {
    return Err(failure(format!(
      "unsupported game marker {version:?}; expected {EXPECTED_GAME_MARKER:?}"
    )));
  }
  Ok(())
}

fn validate_header(header: &ExcelHeader) -> Result<(), ProbeFailure> {
  if header.kind() != ironworks::file::exh::SheetKind::Default {
    return Err(failure(format!(
      "Addon EXH has unsupported row kind: {:?}",
      header.kind()
    )));
  }
  if !header.languages().contains(&ENGLISH) {
    return Err(failure("Addon EXH has no English (language 2) page"));
  }
  if header.row_size() == 0 || header.columns().is_empty() {
    return Err(failure("Addon EXH has no usable row layout"));
  }
  validate_addon_column(header.columns()[0].kind())?;

  for (ordinal, column) in header.columns().iter().enumerate() {
    let width = column_width(column.kind()).ok_or_else(|| {
      failure(format!(
        "Addon column ordinal {ordinal} has unsupported kind {:?}",
        column.kind()
      ))
    })?;
    let end = u32::from(column.offset())
      .checked_add(width)
      .ok_or_else(|| failure(format!("Addon column ordinal {ordinal} offset overflows")))?;
    if end > u32::from(header.row_size()) {
      return Err(failure(format!(
        "Addon column ordinal {ordinal} extends past row_size {}",
        header.row_size()
      )));
    }
  }

  if header.pages().is_empty() {
    return Err(failure("Addon EXH has no EXD page definitions"));
  }
  let mut previous_end = None;
  for page in header.pages() {
    if page.row_count() == 0 {
      return Err(failure("Addon EXH contains an empty page definition"));
    }
    let end = page
      .start_id()
      .checked_add(page.row_count())
      .ok_or_else(|| failure("Addon EXH page ID range overflows u32"))?;
    if previous_end.is_some_and(|previous| page.start_id() < previous) {
      return Err(failure("Addon EXH page definitions overlap or are unsorted"));
    }
    previous_end = Some(end);
  }
  Ok(())
}

fn validate_addon_column(kind: ColumnKind) -> Result<(), ProbeFailure> {
  if !matches!(kind, ColumnKind::String) {
    return Err(failure(format!("Addon column ordinal 0 is {kind:?}, not String")));
  }
  Ok(())
}

fn column_width(kind: ColumnKind) -> Option<u32> {
  Some(match kind {
    ColumnKind::Bool |
    ColumnKind::PackedBool0 |
    ColumnKind::PackedBool1 |
    ColumnKind::PackedBool2 |
    ColumnKind::PackedBool3 |
    ColumnKind::PackedBool4 |
    ColumnKind::PackedBool5 |
    ColumnKind::PackedBool6 |
    ColumnKind::PackedBool7 |
    ColumnKind::Int8 |
    ColumnKind::UInt8 => 1,
    ColumnKind::String => 4,
    ColumnKind::Int16 | ColumnKind::UInt16 => 2,
    ColumnKind::Int32 | ColumnKind::UInt32 | ColumnKind::Float32 => 4,
    ColumnKind::Int64 | ColumnKind::UInt64 => 8
  })
}

fn direct_raw_verification(
  ironworks: &Ironworks,
  exd_path: &str,
  row_id: u32,
  row_size: u16,
  expected_text: &str
) -> Result<RawEvidence, ProbeFailure> {
  let bytes: Vec<u8> = ironworks
    .file(exd_path)
    .map_err(|error| failure(format!("cannot read raw {exd_path}: {error:?}")))?;
  parse_raw_exd(&bytes, row_id, row_size, expected_text)
}

fn parse_raw_exd(bytes: &[u8], row_id: u32, row_size: u16, expected_text: &str) -> Result<RawEvidence, ProbeFailure> {
  if !bytes.starts_with(b"EXDF") {
    return Err(failure("raw Addon EXD has invalid EXDF magic"));
  }

  // EXDF's fixed header is 32 bytes in ironworks 0.4.1. Its index-size
  // field is followed by 8-byte (row ID, absolute offset) definitions.
  let index_size = usize::try_from(read_be_u32(&bytes, 8)?).map_err(|_| failure("EXDF index size overflows usize"))?;
  if index_size == 0 || index_size % 8 != 0 {
    return Err(failure(format!("raw Addon EXD has invalid index size {index_size}")));
  }
  let index_start: usize = 32;
  let index_end = index_start
    .checked_add(index_size)
    .ok_or_else(|| failure("EXDF index range overflows usize"))?;
  if index_end > bytes.len() {
    return Err(failure("raw Addon EXD index extends past the file"));
  }
  let data_offset = index_end;

  let mut row_definition_offset = None;
  let mut row_data_offset = None;
  for definition_offset in (index_start..index_end).step_by(8) {
    if read_be_u32(&bytes, definition_offset)? == row_id {
      if row_definition_offset.is_some() {
        return Err(failure(format!("raw Addon EXD repeats row ID {row_id}")));
      }
      row_definition_offset = Some(definition_offset);
      row_data_offset = Some(
        usize::try_from(read_be_u32(&bytes, definition_offset + 4)?)
          .map_err(|_| failure("EXDF row offset overflows usize"))?
      );
    }
  }
  let row_definition_offset =
    row_definition_offset.ok_or_else(|| failure(format!("raw Addon EXD does not contain row ID {row_id}")))?;
  let row_data_offset = row_data_offset.expect("row definition and offset are set together");
  if row_data_offset < data_offset {
    return Err(failure("raw Addon EXD row offset precedes its data section"));
  }

  let row_data_size = read_be_u32(&bytes, row_data_offset)?;
  let row_count = read_be_u16(&bytes, row_data_offset + 4)?;
  let structured_row_offset = row_data_offset
    .checked_add(6)
    .ok_or_else(|| failure("raw Addon EXD row header overflows usize"))?;
  let row_data_len = usize::try_from(row_data_size).map_err(|_| failure("EXDF row size overflows usize"))?;
  let row_end = structured_row_offset
    .checked_add(row_data_len)
    .ok_or_else(|| failure("raw Addon EXD row range overflows usize"))?;
  if row_end > bytes.len() || usize::from(row_size) > row_data_len {
    return Err(failure("raw Addon EXD row payload is truncated"));
  }

  let string_offset = read_be_u32(&bytes, structured_row_offset)?;
  let field_end = structured_row_offset
    .checked_add(4)
    .ok_or_else(|| failure("Addon field offset overflows usize"))?;
  if field_end > row_end {
    return Err(failure("Addon String field extends outside the raw row"));
  }
  let field_bytes_hex = hex(&bytes[structured_row_offset..field_end]);
  let string_data_offset = structured_row_offset
    .checked_add(usize::from(row_size))
    .ok_or_else(|| failure("Addon fixed-row size overflows usize"))?
    .checked_add(usize::try_from(string_offset).map_err(|_| failure("Addon string offset overflows usize"))?)
    .ok_or_else(|| failure("Addon string offset overflows usize"))?;
  if string_data_offset >= row_end {
    return Err(failure("Addon string offset points outside the raw row"));
  }
  let terminator = bytes[string_data_offset..row_end]
    .iter()
    .position(|byte| *byte == 0)
    .ok_or_else(|| failure("raw Addon string has no NUL terminator"))?;
  let string_end = string_data_offset + terminator + 1;
  let string_bytes = &bytes[string_data_offset..string_end];
  let raw_text = std::str::from_utf8(&string_bytes[..string_bytes.len() - 1])
    .map_err(|error| failure(format!("raw Addon string is not UTF-8: {error}")))?;
  if raw_text != expected_text {
    return Err(failure(format!(
      "raw Addon string {raw_text:?} disagrees with ironworks decoding {expected_text:?}"
    )));
  }

  Ok(RawEvidence {
    row_definition_offset,
    row_data_offset,
    structured_row_offset,
    row_data_size,
    row_count,
    string_offset,
    string_data_offset,
    field_bytes_hex,
    string_bytes_hex: hex(string_bytes)
  })
}

fn read_be_u16(bytes: &[u8], offset: usize) -> Result<u16, ProbeFailure> {
  let end = offset
    .checked_add(2)
    .ok_or_else(|| failure("raw EXD integer offset overflows usize"))?;
  let value = bytes
    .get(offset..end)
    .ok_or_else(|| failure("raw EXD integer extends past the file"))?;
  Ok(u16::from_be_bytes([value[0], value[1]]))
}

fn read_be_u32(bytes: &[u8], offset: usize) -> Result<u32, ProbeFailure> {
  let end = offset
    .checked_add(4)
    .ok_or_else(|| failure("raw EXD integer offset overflows usize"))?;
  let value = bytes
    .get(offset..end)
    .ok_or_else(|| failure("raw EXD integer extends past the file"))?;
  Ok(u32::from_be_bytes([value[0], value[1], value[2], value[3]]))
}

fn hex(bytes: &[u8]) -> String {
  const HEX: &[u8; 16] = b"0123456789abcdef";
  let mut result = String::with_capacity(bytes.len() * 2);
  for byte in bytes {
    result.push(HEX[usize::from(byte >> 4)] as char);
    result.push(HEX[usize::from(byte & 0x0f)] as char);
  }
  result
}

fn write_json(path: &Path, output: &ProbeOutput, game_root: &Path) -> Result<(), ProbeFailure> {
  ensure_destination_parent(path, game_root, "JSON output")?;

  let document = json_document(output);
  let mut file = OpenOptions::new()
    .write(true)
    .create_new(true)
    .open(path)
    .map_err(|error| failure(format!("cannot create fresh JSON output {}: {error}", path.display())))?;
  file
    .write_all(document.as_bytes())
    .map_err(|error| failure(format!("cannot write JSON output {}: {error}", path.display())))?;
  Ok(())
}

fn dump_resources(
  directory: &Path,
  game_root: &Path,
  exh_path: &str,
  exh_bytes: &[u8],
  exd_path: &str,
  exd_bytes: &[u8]
) -> Result<(), ProbeFailure> {
  ensure_destination_parent(directory, game_root, "resource dump")?;
  fs::create_dir(directory).map_err(|error| {
    failure(format!(
      "cannot create fresh resource dump directory {}: {error}",
      directory.display()
    ))
  })?;

  let exh_name = archive_file_name(exh_path)?;
  let exd_name = archive_file_name(exd_path)?;
  write_fresh_bytes(&directory.join(exh_name), exh_bytes)?;
  write_fresh_bytes(&directory.join(exd_name), exd_bytes)?;
  Ok(())
}

fn ensure_destination_parent(path: &Path, game_root: &Path, label: &str) -> Result<(), ProbeFailure> {
  let canonical_root =
    fs::canonicalize(game_root).map_err(|error| failure(format!("cannot canonicalize game root: {error}")))?;
  let parent = path
    .parent()
    .filter(|parent| !parent.as_os_str().is_empty())
    .unwrap_or_else(|| Path::new("."));
  let canonical_parent =
    fs::canonicalize(parent).map_err(|error| failure(format!("cannot canonicalize {label} directory: {error}")))?;
  if canonical_parent.starts_with(&canonical_root) {
    return Err(failure(format!(
      "refusing to write {label} inside the read-only game root"
    )));
  }
  Ok(())
}

fn archive_file_name(path: &str) -> Result<&str, ProbeFailure> {
  path
    .rsplit('/')
    .next()
    .filter(|name| !name.is_empty() && *name != "." && *name != "..")
    .ok_or_else(|| failure(format!("archive path has no safe file name: {path:?}")))
}

fn write_fresh_bytes(path: &Path, bytes: &[u8]) -> Result<(), ProbeFailure> {
  let mut file = OpenOptions::new()
    .write(true)
    .create_new(true)
    .open(path)
    .map_err(|error| failure(format!("cannot create fresh resource {}: {error}", path.display())))?;
  file
    .write_all(bytes)
    .map_err(|error| failure(format!("cannot write resource {}: {error}", path.display())))?;
  Ok(())
}

fn json_document(output: &ProbeOutput) -> String {
  let mut document = String::from("{\n");
  json_line(&mut document, 2, "format", &json_string(OUTPUT_FORMAT), true);
  json_line(
    &mut document,
    2,
    "archive_version",
    &json_string(&output.archive_version),
    true
  );
  json_line(&mut document, 2, "row_size", &output.row_size.to_string(), true);
  json_line(&mut document, 2, "row_kind", &json_string(&output.row_kind), true);

  document.push_str("  \"columns\": [\n");
  for (index, (ordinal, kind, offset)) in output.columns.iter().enumerate() {
    document.push_str("    {\"ordinal\": ");
    document.push_str(&ordinal.to_string());
    document.push_str(", \"kind\": ");
    document.push_str(&json_string(kind));
    document.push_str(", \"offset\": ");
    document.push_str(&offset.to_string());
    document.push('}');
    if index + 1 != output.columns.len() {
      document.push(',');
    }
    document.push('\n');
  }
  document.push_str("  ],\n");

  json_line(&mut document, 2, "positive_row_id", &output.row_id.to_string(), true);
  json_line(
    &mut document,
    2,
    "positive_english_addon",
    &json_string(&output.text),
    true
  );
  json_line(&mut document, 2, "exh_path", &json_string(&output.exh_path), true);
  json_line(&mut document, 2, "exd_path", &json_string(&output.exd_path), true);
  json_line(
    &mut document,
    2,
    "raw_field_hex",
    &json_string(&output.raw.field_bytes_hex),
    true
  );
  json_line(
    &mut document,
    2,
    "raw_extraction_method",
    &json_string(RAW_EXTRACTION_METHOD),
    true
  );

  // Additional provenance remains deterministic but is kept after the stable
  // importer contract above.
  json_line(&mut document, 2, "game_root", &json_string(&output.game_root), true);
  json_line(&mut document, 2, "archive_repository", "\"ffxiv\"", true);
  json_line(&mut document, 2, "archive_category", "\"exd\"", true);
  json_line(&mut document, 2, "sheet", "\"Addon\"", true);
  json_line(&mut document, 2, "languages", &json_u8_array(&output.languages), true);
  json_line(
    &mut document,
    2,
    "page_start_id",
    &output.page_start_id.to_string(),
    true
  );
  json_line(
    &mut document,
    2,
    "page_row_count",
    &output.page_row_count.to_string(),
    true
  );
  json_line(
    &mut document,
    2,
    "rows_examined",
    &output.rows_examined.to_string(),
    true
  );
  json_line(
    &mut document,
    2,
    "verification_scope",
    "\"offline physical EXH/EXD probe; not a generated accessor test\"",
    true
  );
  document.push_str("  \"raw\": {\n");
  json_line(
    &mut document,
    4,
    "row_definition_offset",
    &output.raw.row_definition_offset.to_string(),
    true
  );
  json_line(
    &mut document,
    4,
    "row_data_offset",
    &output.raw.row_data_offset.to_string(),
    true
  );
  json_line(
    &mut document,
    4,
    "structured_row_offset",
    &output.raw.structured_row_offset.to_string(),
    true
  );
  json_line(
    &mut document,
    4,
    "row_data_size",
    &output.raw.row_data_size.to_string(),
    true
  );
  json_line(&mut document, 4, "row_count", &output.raw.row_count.to_string(), true);
  json_line(
    &mut document,
    4,
    "string_offset",
    &output.raw.string_offset.to_string(),
    true
  );
  json_line(
    &mut document,
    4,
    "string_data_offset",
    &output.raw.string_data_offset.to_string(),
    true
  );
  json_line(
    &mut document,
    4,
    "string_bytes_hex",
    &json_string(&output.raw.string_bytes_hex),
    false
  );
  document.push_str("  }\n}\n");
  document
}

fn json_line(document: &mut String, indent: usize, key: &str, value: &str, comma: bool) {
  document.push_str(&" ".repeat(indent));
  document.push_str(&json_string(key));
  document.push_str(": ");
  document.push_str(value);
  if comma {
    document.push(',');
  }
  document.push('\n');
}

fn json_u8_array(values: &[u8]) -> String {
  let values = values.iter().map(u8::to_string).collect::<Vec<_>>().join(", ");
  format!("[{values}]")
}

fn json_string(value: &str) -> String {
  let mut escaped = String::from("\"");
  for character in value.chars() {
    match character {
      '"' => escaped.push_str("\\\""),
      '\\' => escaped.push_str("\\\\"),
      '\u{08}' => escaped.push_str("\\b"),
      '\u{0c}' => escaped.push_str("\\f"),
      '\n' => escaped.push_str("\\n"),
      '\r' => escaped.push_str("\\r"),
      '\t' => escaped.push_str("\\t"),
      character if character.is_control() => {
        escaped.push_str(&format!("\\u{:04x}", character as u32));
      }
      character => escaped.push(character)
    }
  }
  escaped.push('"');
  escaped
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn direct_parser_reports_expected_physical_row_layout() {
    let mut bytes = vec![0; 53];
    bytes[0..4].copy_from_slice(b"EXDF");
    bytes[8..12].copy_from_slice(&8_u32.to_be_bytes());
    bytes[32..36].copy_from_slice(&1_u32.to_be_bytes());
    bytes[36..40].copy_from_slice(&40_u32.to_be_bytes());
    bytes[40..44].copy_from_slice(&7_u32.to_be_bytes());
    bytes[44..46].copy_from_slice(&1_u16.to_be_bytes());
    bytes[46..50].copy_from_slice(&0_u32.to_be_bytes());
    bytes[50..53].copy_from_slice(b"OK\0");

    let evidence = parse_raw_exd(&bytes, 1, 4, "OK").unwrap();
    assert_eq!(evidence.row_definition_offset, 32);
    assert_eq!(evidence.row_data_offset, 40);
    assert_eq!(evidence.structured_row_offset, 46);
    assert_eq!(evidence.field_bytes_hex, "00000000");
    assert_eq!(evidence.string_data_offset, 50);
    assert_eq!(evidence.string_bytes_hex, "4f4b00");
  }

  #[test]
  fn wrong_column_mapping_fails_closed() {
    assert!(validate_addon_column(ColumnKind::String).is_ok());
    assert!(validate_addon_column(ColumnKind::UInt32).is_err());
  }

  #[test]
  fn unsupported_marker_fails_closed() {
    assert!(validate_marker(EXPECTED_GAME_MARKER).is_ok());
    assert!(validate_marker("not-the-supplied-install").is_err());
  }
}
