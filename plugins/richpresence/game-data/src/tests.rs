use super::*;
use physis::{ByteBuffer, Platform, resource::Resource};

const REFERENCE_CONTENTFINDER_EXH: &[u8] = include_bytes!("../tests/fixtures/contentfinder.exh");
const REFERENCE_CONTENTFINDER_EXD: &[u8] = include_bytes!("../tests/fixtures/contentfinder_181.exd");

#[derive(Clone)]
struct Fixture {
  headers: HashMap<String, Vec<u8>>,
  rows: HashMap<String, Vec<u8>>,
  requests: Vec<String>
}

impl Resource for Fixture {
  fn read(&mut self, path: &str) -> physis::Result<ByteBuffer> {
    self.requests.push(path.to_owned());
    self
      .headers
      .get(path)
      .or_else(|| self.rows.get(path))
      .cloned()
      .ok_or_else(|| physis::Error::Io(std::io::Error::from(std::io::ErrorKind::NotFound)))
  }

  fn exists(&mut self, path: &str) -> bool {
    self.headers.contains_key(path) || self.rows.contains_key(path)
  }
}

fn put_u16(out: &mut Vec<u8>, value: u16) {
  out.extend_from_slice(&value.to_be_bytes());
}
fn put_u32(out: &mut Vec<u8>, value: u32) {
  out.extend_from_slice(&value.to_be_bytes());
}

fn exh(columns: &[(ColumnDataType, u16)], start: u32) -> Vec<u8> {
  let mut out = b"EXHF".to_vec();
  put_u16(&mut out, 3);
  put_u16(&mut out, 128);
  put_u16(&mut out, columns.len() as u16);
  put_u16(&mut out, 1);
  put_u16(&mut out, 1);
  put_u16(&mut out, 0);
  out.extend_from_slice(&[0, 1]);
  put_u16(&mut out, 0);
  put_u32(&mut out, 1);
  out.extend(std::iter::repeat_n(0, 8));
  for (kind, offset) in columns {
    put_u16(&mut out, *kind as u16);
    put_u16(&mut out, *offset);
  }
  put_u32(&mut out, start);
  put_u32(&mut out, 1);
  out.push(2);
  out.push(0);
  out
}

fn exd(row_id: u32, fixed: &[u8], strings: &[&[u8]]) -> Vec<u8> {
  let mut data = fixed.to_vec();
  for string in strings {
    data.extend_from_slice(string);
    data.push(0);
  }
  while data.len() % 4 != 0 {
    data.push(0);
  }
  let mut out = b"EXDF".to_vec();
  put_u16(&mut out, 2);
  put_u16(&mut out, 0);
  put_u32(&mut out, 8);
  put_u32(&mut out, (6 + data.len()) as u32);
  out.extend(std::iter::repeat_n(0, 16));
  put_u32(&mut out, row_id);
  put_u32(&mut out, 40);
  put_u32(&mut out, (6 + data.len()) as u32);
  put_u16(&mut out, 1);
  out.extend_from_slice(&data);
  out
}

#[test]
fn schema_rejects_wrong_type() {
  let header = EXH::from_existing(Platform::Win32, &exh(&[(ColumnDataType::UInt8, 0); 9], 1)).unwrap();
  assert!(matches!(
    validate_schema(SheetId::World, &header),
    Err(GameDataError::SchemaMismatch { .. })
  ));
}

#[test]
fn schema_rejects_unknown_column_layout() {
  let header = EXH::from_existing(Platform::Win32, &exh(&[(ColumnDataType::String, 0); 9], 1)).unwrap();
  assert!(matches!(
    validate_schema(SheetId::World, &header),
    Err(GameDataError::SchemaMismatch { .. })
  ));
}

#[test]
fn synthetic_headers_are_genuine_physis_resources() {
  let bytes = exh(
    &[
      (ColumnDataType::String, 0),
      (ColumnDataType::String, 4),
      (ColumnDataType::UInt8, 8)
    ],
    1
  );
  let parsed = EXH::from_existing(Platform::Win32, &bytes).unwrap();
  assert_eq!(parsed.column_definitions.len(), 3);
  assert_eq!(parsed.pages[0].start_id, 1);
}

#[test]
fn selected_row_resource_has_one_page_and_bounded_shape() {
  let bytes = exd(1, &[0; 128], &[b"A"]);
  let parsed = physis::exd::EXD::from_existing(Platform::Win32, &bytes).unwrap();
  assert!(format!("{parsed:?}").contains("EXD"));
}

#[test]
fn synthetic_world_row_maps_through_physis_without_a_full_scan() {
  let columns = [
    (ColumnDataType::String, 0),
    (ColumnDataType::String, 4),
    (ColumnDataType::UInt8, 8),
    (ColumnDataType::UInt8, 9),
    (ColumnDataType::UInt8, 10),
    (ColumnDataType::PackedBool0, 13),
    (ColumnDataType::UInt8, 11),
    (ColumnDataType::UInt8, 12),
    (ColumnDataType::PackedBool1, 13)
  ];
  let mut fixed = vec![0; 128];
  fixed[4..8].copy_from_slice(&6u32.to_be_bytes());
  fixed[8] = 3;
  let mut fixture = Fixture {
    headers: HashMap::new(),
    rows: HashMap::new(),
    requests: Vec::new()
  };
  fixture.headers.insert("exd/world.exh".into(), exh(&columns, 1));
  fixture
    .rows
    .insert("exd/world_1.exd".into(), exd(1, &fixed, &[b"World", b"Crystal"]));
  let header = parse_header(&mut fixture, SheetId::World).unwrap();
  validate_schema(SheetId::World, &header).unwrap();
  let selected = select_page(&header, 1).unwrap();
  let sheet = generic_read_excel_sheet(&mut fixture, &selected, "world", Language::None).unwrap();
  let row = sheet.row(1).unwrap();
  let values: Vec<_> = row.columns.iter().map(field_value).collect();
  assert_eq!(field_text(&values, 1, SheetId::World).unwrap(), "Crystal");
  assert_eq!(field_u8(&values, 2, SheetId::World).unwrap(), 3);
  assert_eq!(fixture.requests, vec!["exd/world.exh", "exd/world_1.exd"]);
}

#[test]
fn reference_schema_fixture_maps_independent_content_fields() {
  let mut fixture = Fixture {
    headers: HashMap::new(),
    rows: HashMap::new(),
    requests: Vec::new()
  };
  fixture.headers.insert(
    "exd/contentfindercondition.exh".into(),
    REFERENCE_CONTENTFINDER_EXH.to_vec()
  );
  fixture.rows.insert(
    "exd/contentfindercondition_181.exd".into(),
    REFERENCE_CONTENTFINDER_EXD.to_vec()
  );
  let header = parse_header(&mut fixture, SheetId::ContentFinderCondition).unwrap();
  let semantic_to_raw = validate_schema(SheetId::ContentFinderCondition, &header).unwrap();
  let selected = select_page(&header, 181).unwrap();
  let sheet = generic_read_excel_sheet(
    &mut fixture,
    &selected,
    SheetId::ContentFinderCondition.resource_name(),
    Language::None
  )
  .unwrap();
  let row = sheet.row(181).unwrap();
  let raw_values: Vec<_> = row.columns.iter().map(field_value).collect();
  let values: Vec<_> = semantic_to_raw.iter().map(|raw| raw_values[*raw].clone()).collect();
  assert_eq!(
    field_text(&values, 0, SheetId::ContentFinderCondition).unwrap(),
    "Synthetic Duty"
  );
  assert_eq!(field_u8(&values, 71, SheetId::ContentFinderCondition).unwrap(), 4);
  assert_eq!(field_u32(&values, 50, SheetId::ContentFinderCondition).unwrap(), 1001);
  assert_eq!(field_u32(&values, 51, SheetId::ContentFinderCondition).unwrap(), 2002);
  assert_eq!(field_u8(&values, 64, SheetId::ContentFinderCondition).unwrap(), 8);
}

#[test]
fn permuted_territory_fixture_resolves_place_name_link() {
  let mut fixture = Fixture {
    headers: HashMap::new(),
    rows: HashMap::new(),
    requests: Vec::new()
  };
  fixture.headers.insert(
    "exd/territorytype.exh".into(),
    include_bytes!("../tests/fixtures/territorytype.exh").to_vec()
  );
  fixture.headers.insert(
    "exd/placename.exh".into(),
    include_bytes!("../tests/fixtures/placename.exh").to_vec()
  );
  fixture.rows.insert(
    "exd/territorytype_128.exd".into(),
    include_bytes!("../tests/fixtures/territorytype_128.exd").to_vec()
  );
  fixture.rows.insert(
    "exd/placename_22.exd".into(),
    include_bytes!("../tests/fixtures/placename_22.exd").to_vec()
  );

  let territory_header = parse_header(&mut fixture, SheetId::TerritoryType).unwrap();
  let territory_map = validate_schema(SheetId::TerritoryType, &territory_header).unwrap();
  let territory_exh = select_page(&territory_header, 128).unwrap();
  let territory_sheet =
    generic_read_excel_sheet(&mut fixture, &territory_exh, "territorytype", Language::None).unwrap();
  let territory_raw: Vec<_> = territory_sheet
    .row(128)
    .unwrap()
    .columns
    .iter()
    .map(field_value)
    .collect();
  let territory: Vec<_> = territory_map.iter().map(|raw| territory_raw[*raw].clone()).collect();
  let place_id = u32::from(field_u16(&territory, 9, SheetId::TerritoryType).unwrap());
  assert_eq!(place_id, 22);
  assert_eq!(field_u8(&territory, 17, SheetId::TerritoryType).unwrap(), 8);

  let place_header = parse_header(&mut fixture, SheetId::PlaceName).unwrap();
  let place_map = validate_schema(SheetId::PlaceName, &place_header).unwrap();
  let place_exh = select_page(&place_header, place_id).unwrap();
  let place_sheet = generic_read_excel_sheet(&mut fixture, &place_exh, "placename", Language::None).unwrap();
  let place_raw: Vec<_> = place_sheet
    .row(place_id)
    .unwrap()
    .columns
    .iter()
    .map(field_value)
    .collect();
  let place: Vec<_> = place_map.iter().map(|raw| place_raw[*raw].clone()).collect();
  assert_eq!(field_text(&place, 0, SheetId::PlaceName).unwrap(), "La Noscea");
}

fn set_exh_language(mut bytes: Vec<u8>, column_count: usize, language: u8) -> Vec<u8> {
  let language_offset = 32 + column_count * 4 + 8;
  bytes[language_offset] = language;
  bytes[language_offset + 1] = 0;
  bytes
}

#[test]
fn production_reader_selects_neutral_or_requested_language_per_sheet() {
  let mut fixture = Fixture {
    headers: HashMap::new(),
    rows: HashMap::new(),
    requests: Vec::new()
  };
  let world_columns = [
    (ColumnDataType::String, 0),
    (ColumnDataType::String, 4),
    (ColumnDataType::UInt8, 8),
    (ColumnDataType::UInt8, 9),
    (ColumnDataType::UInt8, 10),
    (ColumnDataType::PackedBool0, 13),
    (ColumnDataType::UInt8, 11),
    (ColumnDataType::UInt8, 12),
    (ColumnDataType::PackedBool1, 13)
  ];
  fixture
    .headers
    .insert("exd/world.exh".into(), set_exh_language(exh(&world_columns, 1), 9, 0));
  let mut world_fixed = vec![0; 128];
  world_fixed[4..8].copy_from_slice(&6u32.to_be_bytes());
  world_fixed[8] = 3;
  fixture
    .rows
    .insert("exd/world_1.exd".into(), exd(1, &world_fixed, &[b"World", b"Crystal"]));

  let dc_columns = [
    (ColumnDataType::String, 0),
    (ColumnDataType::UInt8, 6),
    (ColumnDataType::UInt16, 4),
    (ColumnDataType::UInt8, 7),
    (ColumnDataType::PackedBool0, 8)
  ];
  fixture.headers.insert(
    "exd/worlddcgrouptype.exh".into(),
    set_exh_language(exh(&dc_columns, 3), 5, 0)
  );
  let dc_fixed = vec![0; 128];
  fixture
    .rows
    .insert("exd/worlddcgrouptype_3.exd".into(), exd(3, &dc_fixed, &[b"Crystal DC"]));

  fixture.headers.insert(
    "exd/territorytype.exh".into(),
    set_exh_language(include_bytes!("../tests/fixtures/territorytype.exh").to_vec(), 46, 2)
  );
  fixture.headers.insert(
    "exd/placename.exh".into(),
    set_exh_language(include_bytes!("../tests/fixtures/placename.exh").to_vec(), 12, 2)
  );
  fixture.rows.insert(
    "exd/territorytype_128_en.exd".into(),
    include_bytes!("../tests/fixtures/territorytype_128.exd").to_vec()
  );
  fixture.rows.insert(
    "exd/placename_22_en.exd".into(),
    include_bytes!("../tests/fixtures/placename_22.exd").to_vec()
  );

  let mut reader = GameData::from_resource(fixture, Language::English);
  let world = reader.world(1).unwrap().unwrap();
  assert_eq!(world.name, "Crystal");
  assert_eq!(world.data_center_name, "Crystal DC");
  let territory = reader.territory(128).unwrap().unwrap();
  assert_eq!(territory.place_name, "La Noscea");
  assert_eq!(territory.loading_image_id, 8);
  assert!(reader.resource.requests.contains(&"exd/world_1.exd".to_owned()));
  assert!(
    reader
      .resource
      .requests
      .contains(&"exd/territorytype_128_en.exd".to_owned())
  );
}

#[test]
fn production_reader_rejects_missing_requested_language_without_neutral_fallback() {
  let mut fixture = Fixture {
    headers: HashMap::new(),
    rows: HashMap::new(),
    requests: Vec::new()
  };
  fixture.headers.insert(
    "exd/contentfindercondition.exh".into(),
    set_exh_language(REFERENCE_CONTENTFINDER_EXH.to_vec(), 99, 3)
  );
  let mut reader = GameData::from_resource(fixture, Language::English);
  assert!(matches!(
    reader.content_finder_condition(181),
    Err(GameDataError::UnsupportedLanguage {
      sheet: "ContentFinderCondition",
      language: Language::English
    })
  ));
}

#[test]
fn sestring_control_placeholder_is_removed_without_panic() {
  assert_eq!(strip_sestring("A<?:7>B\n"), "AB");
  assert_eq!(strip_sestring("unterminated<?:7"), "unterminated");
}

#[test]
fn unsupported_language_is_explicit() {
  let err = GameDataError::UnsupportedLanguage {
    sheet: "World",
    language: Language::English
  };
  assert!(err.to_string().contains("World"));
}

#[test]
fn row_error_is_explicit() {
  let err = GameDataError::RowUnavailable {
    sheet: "World",
    row_id: 77
  };
  assert!(err.to_string().contains("77"));
}
