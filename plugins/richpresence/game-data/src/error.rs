use std::fmt;

use super::{GameDataError, SCHEMA_SOURCE};

impl fmt::Display for GameDataError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      GameDataError::InvalidGameDirectory => f.write_str("the supplied game/ directory is unavailable"),
      GameDataError::UnsupportedLanguage { sheet, language } => {
        write!(f, "{sheet} does not advertise language {language:?}")
      }
      GameDataError::UnsupportedField { sheet, field, detail } => write!(f, "{sheet}.{field} is unavailable: {detail}"),
      GameDataError::MissingSheet { sheet } => write!(f, "{sheet} EXH/EXD is unavailable"),
      GameDataError::SchemaMismatch { sheet, detail } => {
        write!(f, "{sheet} schema mismatch ({detail}); source: {SCHEMA_SOURCE}")
      }
      GameDataError::RowUnavailable { sheet, row_id } => write!(f, "{sheet} row {row_id} is unavailable"),
      GameDataError::Malformed { sheet, detail } => write!(f, "{sheet} data is malformed ({detail})"),
      GameDataError::WrongField {
        sheet,
        ordinal,
        expected
      } => write!(f, "{sheet} field {ordinal} is not {expected}")
    }
  }
}

impl std::error::Error for GameDataError {}
