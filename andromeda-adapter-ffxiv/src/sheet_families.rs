//! Independent compiled sheet contracts selected by a build's data manifest.
use crate::sheet_schema::SheetFieldDescriptor;

#[rustfmt::skip]
#[path = "sheet_schema/recovered33.rs"]
mod recovered33;

#[cfg(test)]
mod tests;

pub(crate) struct HeaderContract {
  pub sheet: &'static str,
  pub row_size: u16,
  pub columns: &'static [(u16, u16)]
}

/// Generated scalar normalization over one validated physical field.
pub(crate) struct ScalarProjection {
  pub sheet: &'static str,
  pub path: &'static str,
  pub ordinal: u32,
  pub source_ordinal: u32,
  pub source_kind: u32,
  pub value_kind: u32,
  pub default: u64,
  pub cases: &'static [(u64, u64)]
}

pub(crate) use crate::profiles::sheets::SheetImplementation as SheetFamily;

impl SheetFamily {
  pub fn projections(self, sheet: &str) -> impl Iterator<Item = &'static ScalarProjection> {
    let projections = match self {
      Self::Pinned => &[][..],
      Self::Recovered33 => recovered33::PROJECTIONS
    };
    projections.iter().filter(move |projection| projection.sheet == sheet)
  }
  pub fn includes(self, sheet: &str) -> bool {
    match self {
      Self::Pinned => true,
      Self::Recovered33 => recovered33::HEADERS.iter().any(|entry| entry.sheet == sheet)
    }
  }

  pub fn descriptors(self) -> impl Iterator<Item = &'static SheetFieldDescriptor> {
    static RECOVERED_SHARDS: &[&[SheetFieldDescriptor]] = &[recovered33::DESCRIPTORS];
    let shards: &'static [&'static [SheetFieldDescriptor]] = match self {
      Self::Pinned => crate::sheet_schema::DESCRIPTOR_SHARDS,
      Self::Recovered33 => RECOVERED_SHARDS
    };
    shards.iter().flat_map(|shard| shard.iter())
  }

  pub fn validate_physical(self, sheet: &str, header: &ironworks::file::exh::ExcelHeader) -> Result<(), String> {
    if self == Self::Pinned {
      return Ok(());
    }
    if recovered33::INPUT_MANIFEST_SHA256 != andromeda_ffxiv_api::data_abi::RECOVERED_33_SHEET_SCHEMA {
      return Err("recovered generated sheet identity differs from published identity".into());
    }
    let expected = recovered33::HEADERS
      .iter()
      .find(|entry| entry.sheet == sheet)
      .ok_or_else(|| format!("{sheet}: no compiled recovered sheet contract"))?;
    if !matches!(header.kind(), ironworks::file::exh::SheetKind::Default) ||
      header.row_size() != expected.row_size ||
      header.columns().len() != expected.columns.len() ||
      header
        .columns()
        .iter()
        .zip(expected.columns)
        .any(|(actual, &(kind, offset))| actual.kind() as u16 != kind || actual.offset() != offset)
    {
      return Err(format!("{sheet}: recovered physical EXH contract mismatch"));
    }
    Ok(())
  }
}
