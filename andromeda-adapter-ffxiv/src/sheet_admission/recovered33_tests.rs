//! Actual installation, production metadata checks and selected data ABI.
//! Native module authorization is established separately by profile/runtime tests.
use super::*;
use crate::{
  sheet_data_encode::{EncodedRowValues, encode_row_values},
  sheet_data_provider::SheetDataProvider,
  sheet_families::SheetFamily
};
use andromeda_abi::AN_OK;
use andromeda_common::adapters::{InterfaceProvider, OptionalSessionAttachment};
use andromeda_ffxiv_api::data_abi::{AnFfxivDataMetadataV1, AnFfxivDataV1, RECOVERED_33_SHEET_SCHEMA};
use std::sync::Arc;

fn row(data: &SheetDataLocal, sheet: &str, language: u8, id: u32) -> EncodedRowValues {
  let header = data.read_header(sheet).expect("installed EXH");
  let row = data.read_row(sheet, language, id, None).expect("installed EXD row");
  encode_row_values(SheetFamily::Recovered33, sheet, &header, &row).expect("selected physical schema")
}

fn text(row: &EncodedRowValues, ordinal: u32) -> &str {
  let field = row.values.iter().find(|value| value.ordinal == ordinal).unwrap();
  std::str::from_utf8(&row.bytes[field.bytes_offset as usize..(field.bytes_offset + field.bytes_len) as usize]).unwrap()
}

#[test]
#[ignore = "requires the read-only 3.3 installation; production metadata checks, no Wine exception"]
fn installed_recovered_schema_reads_rows_and_publishes_selected_identity() {
  let root = std::env::var_os("ANDROMEDA_FFXIV_33_SHEET_ROOT").expect("installed 3.3 game root");
  let profile = crate::profiles::reviewed_production_profiles()
    .iter()
    .find(|profile| {
      profile
        .sheet_schema
        .is_some_and(|schema| schema.schema_input_manifest_sha256 == RECOVERED_33_SHEET_SCHEMA)
    })
    .expect("registered recovered profile");
  assert!(profile_is_admitted(profile, profile, &profile.fingerprint));
  assert!(!marker_is_admitted(profile, APPROVED_MARKER_REVISION));
  let data = Arc::new(open_selected_root(Path::new(&root), 33, profile).expect("production installed-data admission"));
  assert_eq!(data.identity().marker_revision, "2016.07.05.0000.0001");
  assert_eq!(data.identity().schema_input_manifest, RECOVERED_33_SHEET_SCHEMA);
  assert_eq!(
    data.sheet_names().unwrap().as_ref(),
    [
      "ClassJob",
      "OnlineStatus",
      "PlaceName",
      "TerritoryType",
      "World",
      "WorldDCGroupType"
    ]
  );
  for (territory, place, expected, image) in [(132, 52, "New Gridania", 3), (418, 2300, "Foundation", 5)] {
    let territory = row(&data, "TerritoryType", 0, territory);
    assert_eq!(
      territory
        .values
        .iter()
        .find(|value| value.ordinal == 5)
        .unwrap()
        .value_u64,
      u64::from(place)
    );
    assert_eq!(text(&row(&data, "PlaceName", 2, place), 0), expected);
    let loading = territory
      .values
      .iter()
      .find(|value| value.ordinal == andromeda_ffxiv_api::data_abi::AN_FFXIV_DERIVED_ORDINAL_BASE)
      .unwrap();
    assert_eq!(loading.value_u64, image);
    assert_eq!(loading.flags, andromeda_ffxiv_api::data_abi::AN_FFXIV_FIELD_DERIVED);
  }
  for (world, name, center, center_name) in [(23, "Asura", 3, "Mana"), (67, "Shiva", 6, "Chaos")] {
    let world = row(&data, "World", 0, world);
    assert_eq!(text(&world, 0), name);
    assert_eq!(
      world.values.iter().find(|value| value.ordinal == 2).unwrap().value_u64,
      u64::from(center)
    );
    assert_eq!(text(&row(&data, "WorldDCGroupType", 0, center), 0), center_name);
  }
  assert_eq!(text(&row(&data, "ClassJob", 2, 19), 1), "PLD");
  assert_eq!(text(&row(&data, "OnlineStatus", 2, 17), 2), "Away from Keyboard");
  assert!(data.read_header("Map").is_err(), "unreviewed sheet remains unavailable");

  let provider = SheetDataProvider::new(data.clone(), Arc::new(crate::factory_runtime_tests::NoopSession));
  let mut token = 0u8;
  let context = (&mut token as *mut u8).cast();
  provider.bind_session(1, context as usize).unwrap();
  assert_eq!(provider.activate_session(1), AN_OK);
  let view = provider.resolve(context).unwrap();
  let table = unsafe { &*view.as_ptr().cast::<AnFfxivDataV1>() };
  let mut metadata = AnFfxivDataMetadataV1::default();
  let mut bytes = [0u8; 256];
  let (mut count, mut required) = (0, 0);
  assert_eq!(
    unsafe {
      table.metadata.unwrap()(
        context,
        33,
        &mut metadata,
        1,
        bytes.as_mut_ptr(),
        bytes.len() as u64,
        &mut count,
        &mut required
      )
    },
    AN_OK
  );
  assert_eq!(count, 1);
  assert_eq!(metadata.generation, 33);
  assert_eq!(metadata.sheet_count, 6);
  let schema =
    &bytes[metadata.schema_id_offset as usize..(metadata.schema_id_offset + metadata.schema_id_len) as usize];
  assert_eq!(schema, RECOVERED_33_SHEET_SCHEMA.as_bytes());
  provider.close_session(1).unwrap();
  data.set_marker_observation_for_test("changed-marker-observation");
  assert!(data.read_row("TerritoryType", 0, 132, None).is_err());
  println!(
    "RECOVERED_33_INSTALLED_DATA_BODY_DONE production_metadata=true sheets=6 rows=10 joins=4 loading_images=2 public_schema=selected marker_change=retired native_module_authorization=separate"
  );
}
