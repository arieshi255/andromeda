//! Isolated execution fixture for the generated FFXIV 3.3 `Addon` projection.
//!
//! `FFXIV33_ADDON_RS` is supplied by the parent validation lane and points at
//! the generated candidate.  Keeping the include at compile time ensures this
//! fixture exercises the emitted source rather than a hand-written duplicate.

pub mod error {
  use std::{error::Error, fmt};

  use ironworks::excel::Field;

  #[derive(Debug)]
  pub struct PopulateError {
    inner: String
  }

  impl fmt::Display for PopulateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
      formatter.write_str(&self.inner)
    }
  }

  impl Error for PopulateError {}

  impl From<ironworks::Error> for PopulateError {
    fn from(error: ironworks::Error) -> Self {
      Self {
        inner: error.to_string()
      }
    }
  }

  impl From<Field> for PopulateError {
    fn from(field: Field) -> Self {
      Self {
        inner: format!("Read unexpected field {field:?}")
      }
    }
  }
}

pub mod metadata {
  use ironworks::excel::{Row, SheetMetadata};
  use std::marker::PhantomData;

  use crate::error::PopulateError;

  pub trait MetadataAdapter {
    fn name() -> String;
    fn populate(row: &Row) -> Result<Self, PopulateError>
    where
      Self: Sized;
  }

  pub fn for_type<S>() -> SheetType<S> {
    SheetType {
      _sheet: PhantomData::<S>::default()
    }
  }

  pub struct SheetType<S> {
    _sheet: PhantomData<S>
  }

  impl<S: MetadataAdapter> SheetMetadata for SheetType<S> {
    fn name(&self) -> String {
      S::name()
    }

    type Row = S;
    type Error = PopulateError;

    fn populate_row(&self, row: Row) -> Result<Self::Row, Self::Error> {
      S::populate(&row)
    }
  }
}

// This path is deliberately compile-time configured by the validation owner.
// Do not replace this with a checked-in hand-authored projection.
include!(env!("FFXIV33_ADDON_RS"));

#[cfg(test)]
mod tests {
  use std::{env, path::PathBuf};

  use ironworks::{
    excel::{Excel, Mapper as _},
    ffxiv::{FsResource, Mapper},
    file::exh::{ColumnKind, ExcelHeader, SheetKind},
    sqpack::SqPack,
    Ironworks
  };

  use crate::{metadata::for_type, Addon};

  fn approved_game_root() -> PathBuf {
    let root = env::var_os("FFXIV33_GAME_ROOT")
      .map(PathBuf::from)
      .expect("FFXIV33_GAME_ROOT must identify the user-approved FFXIV 3.3 game root");
    assert!(
      root.is_dir(),
      "FFXIV33_GAME_ROOT is not a directory: {}",
      root.display()
    );
    root
  }

  fn with_game_excel<T>(test: impl FnOnce(&Ironworks, &Excel<'_>) -> T) -> T {
    let root = approved_game_root();
    let resource = FsResource::at(&root);
    let mut ironworks = Ironworks::new();
    ironworks.add_resource(SqPack::new(resource));
    let excel = Excel::with().language(2).build(&ironworks, Mapper::new());
    test(&ironworks, &excel)
  }

  fn assert_addon_header(ironworks: &Ironworks) {
    let mapper = Mapper::new();
    let path = mapper.exh("Addon");
    let header: ExcelHeader = ironworks
      .file(&path)
      .unwrap_or_else(|error| panic!("cannot read/parse {path}: {error:?}"));

    assert_eq!(header.row_size(), 4, "Addon EXH row_size changed");
    assert_eq!(header.kind(), SheetKind::Default, "Addon EXH row kind changed");
    assert_eq!(header.columns().len(), 1, "Addon EXH column count changed");
    assert!(
      matches!(header.columns()[0].kind(), ColumnKind::String),
      "Addon EXH column kind changed"
    );
    assert_eq!(header.columns()[0].offset(), 0, "Addon EXH column offset changed");
  }

  #[test]
  fn generated_accessor_reads_real_addon_row_one() {
    with_game_excel(|ironworks, excel| {
      assert_addon_header(ironworks);

      let sheet = excel
        .sheet(for_type::<Addon>())
        .expect("Addon metadata sheet must exist in the approved game root");
      let addon = sheet.row(1).expect("Addon row ID 1 must exist");

      assert_eq!(addon.r#text.r#text.to_string(), "OK");
    });
  }

  #[test]
  fn generated_accessor_rejects_wrong_ordinal_on_real_row() {
    with_game_excel(|ironworks, excel| {
      assert_addon_header(ironworks);

      let raw_sheet = excel
        .sheet("Addon")
        .expect("Addon raw sheet must exist in the approved game root");
      let row = raw_sheet.row(1).expect("Addon row ID 1 must exist");

      // The generated `offset` parameter is the focused mutation seam: the
      // emitted ordinal 0 becomes ordinal 1 without changing the candidate.
      let result = Addon::populate(&row, 1);
      assert!(result.is_err(), "mutated Addon ordinal unexpectedly decoded row ID 1");
    });
  }
}
