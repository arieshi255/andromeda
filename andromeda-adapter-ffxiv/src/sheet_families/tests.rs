use super::*;
use crate::{
  sheet_data_encode::{encode_field_descriptors, encode_row_values},
  sheet_reader::RowRead,
  sheet_schema_gate
};
use ironworks::file::{File, exd::ExcelData, exh::ExcelHeader};
use std::path::Path;

#[test]
fn recovered_schema_is_independent_and_exposes_only_reviewed_sheets() {
  let family = SheetFamily::select(andromeda_ffxiv_api::data_abi::RECOVERED_33_SHEET_SCHEMA).unwrap();
  assert_eq!(family, SheetFamily::Recovered33);
  assert_eq!(family.descriptors().count(), 91);
  assert!(family.includes("World") && family.includes("WorldDCGroupType"));
  assert!(!family.includes("Map"));
  assert!(SheetFamily::select("2016.07.05.0000.0001").is_none());
  assert!(SheetFamily::select(crate::profiles::recovered33::IR_SHA256).is_none());
}

fn row(root: &Path, sheet: &str, page: &str, id: u32) -> crate::sheet_data_encode::EncodedRowValues {
  let header_bytes = std::fs::read(root.join(format!("{sheet}.exh"))).unwrap();
  let header = ExcelHeader::read(header_bytes.clone()).unwrap();
  let family = SheetFamily::Recovered33;
  sheet_schema_gate::validate_sheet_for(family, sheet, &header).unwrap();
  assert!(sheet_schema_gate::validate_sheet_for(SheetFamily::Pinned, sheet, &header).is_err());
  let fields = encode_field_descriptors(family, sheet, &header).unwrap();
  assert_eq!(
    fields.fields.len(),
    header.columns().len() + family.projections(sheet).count()
  );
  for field in &fields.fields {
    use andromeda_ffxiv_api::data_abi::*;
    if field.ordinal >= AN_FFXIV_DERIVED_ORDINAL_BASE {
      assert_eq!(field.flags, AN_FFXIV_FIELD_DERIVED);
      assert_eq!(
        &fields.bytes[field.name_offset as usize..(field.name_offset + field.name_len) as usize],
        b"loading_image"
      );
    } else {
      assert_eq!(field.flags, 0);
    }
  }
  // Real captured headers, with one independent physical property changed.
  for (at, value) in [(6, 0u16), (16, 2), (32, 7), (34, 2)] {
    let mut bytes = header_bytes.clone();
    bytes[at..at + 2].copy_from_slice(&value.to_be_bytes());
    let changed = ExcelHeader::read(bytes).unwrap();
    assert!(
      encode_field_descriptors(family, sheet, &changed).is_err(),
      "{sheet} mutation at {at}"
    );
  }
  let page = ExcelData::read(std::fs::read(root.join(format!("{sheet}_{page}.exd"))).unwrap()).unwrap();
  let row = RowRead {
    generation: 1,
    sheet: sheet.into(),
    language: 2,
    row: id,
    subrow: None,
    encoded: page.row_data(id).unwrap().to_vec().into_boxed_slice()
  };
  encode_row_values(family, sheet, &header, &row).unwrap()
}

fn text(row: &crate::sheet_data_encode::EncodedRowValues, ordinal: u32) -> &str {
  let field = row.values.iter().find(|value| value.ordinal == ordinal).unwrap();
  std::str::from_utf8(&row.bytes[field.bytes_offset as usize..(field.bytes_offset + field.bytes_len) as usize]).unwrap()
}

#[test]
#[ignore = "requires hash-verified captured 3.3 EXH/EXDF resources"]
fn captured_recovered_rows_encode_and_reject_cross_family_physical_changes() {
  let root = std::env::var_os("ANDROMEDA_FFXIV_33_RESOURCES").expect("captured resource directory");
  let root = Path::new(&root);
  for (territory, place, expected) in [(132, 52, "New Gridania"), (418, 2300, "Foundation")] {
    let encoded = row(root, "TerritoryType", "1", territory);
    assert_eq!(
      encoded
        .values
        .iter()
        .find(|value| value.ordinal == 5)
        .unwrap()
        .value_u64,
      u64::from(place)
    );
    assert_eq!(text(&row(root, "PlaceName", "0_en", place), 0), expected);
  }
  let job = row(root, "ClassJob", "0_en", 19);
  assert_eq!(text(&job, 0), "paladin");
  assert_eq!(text(&job, 1), "PLD");
  let status = row(root, "OnlineStatus", "0_en", 17);
  assert_eq!(text(&status, 2), "Away from Keyboard");
  for (world, name, dc, dc_name) in [(23, "Asura", 3, "Mana"), (67, "Shiva", 6, "Chaos")] {
    let value = row(root, "World", "0", world);
    assert_eq!(text(&value, 0), name);
    assert_eq!(
      value.values.iter().find(|v| v.ordinal == 2).unwrap().value_u64,
      dc as u64
    );
    assert_eq!(text(&row(root, "WorldDCGroupType", "0", dc), 0), dc_name);
  }
  for (territory, expected) in [
    (129, 2),
    (132, 3),
    (130, 4),
    (155, 5),
    (156, 6),
    (418, 5),
    (401, 7),
    (398, 8)
  ] {
    use andromeda_ffxiv_api::data_abi::*;
    let value = row(root, "TerritoryType", "1", territory);
    assert_eq!(value.values.len(), 30);
    assert_eq!(value.values[7].ordinal, 7);
    assert_eq!(value.values[7].flags, 0, "physical ExclusiveType is unchanged");
    let image = value
      .values
      .iter()
      .find(|v| v.ordinal == AN_FFXIV_DERIVED_ORDINAL_BASE)
      .unwrap();
    assert_eq!(
      (image.value_u64, image.flags, image.value_kind),
      (expected, AN_FFXIV_FIELD_DERIVED, AN_FFXIV_VALUE_UNSIGNED8)
    );
  }
  println!(
    "RECOVERED_33_SHEET_BODY_DONE sheets=6 world_joins=2 territory_joins=2 normalized_images=8 physical_rejections=checked"
  );
}
