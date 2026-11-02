//! Bounded, read-only FFXIV Excel data for the Rich Presence worker.
//!
//! The caller supplies the exact `game/` directory and language.  This crate
//! does not discover installations, scan sheets, or perform work on a frame
//! callback.  Metadata is checked once per sheet and selected rows are kept in
//! a small bounded cache; callers should own one provider on their worker.
//! Requested language is preferred per sheet, with `Language::None` reserved
//! for sheets that explicitly advertise neutral data.

use std::{
  collections::{HashMap, VecDeque},
  panic::{AssertUnwindSafe, catch_unwind},
  path::Path
};

use physis::{
  Platform, ReadableFile, WritableFile,
  excel::Field,
  exh::{ColumnDataType, EXH},
  resource::{Resource, SqPackResource, generic_read_excel_sheet, generic_read_excel_sheet_header}
};

pub use physis::Language;

mod error;

const DEFAULT_ROW_CACHE_LIMIT: usize = 128;
const SCHEMA_SOURCE: &str = "xivdev/EXDSchema@e773c41a90aed788cf4c1c48469fa85618ef01fb; Lumina.Excel.Generator@f79754d7659243cbc2b2a0d9ec55c66319aa42a9";

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum SheetId {
  World,
  WorldDcGroupType,
  ClassJob,
  PlaceName,
  TerritoryType,
  OnlineStatus,
  ContentFinderCondition
}

impl SheetId {
  fn name(self) -> &'static str {
    match self {
      Self::World => "World",
      Self::WorldDcGroupType => "WorldDCGroupType",
      Self::ClassJob => "ClassJob",
      Self::PlaceName => "PlaceName",
      Self::TerritoryType => "TerritoryType",
      Self::OnlineStatus => "OnlineStatus",
      Self::ContentFinderCondition => "ContentFinderCondition"
    }
  }

  fn resource_name(self) -> &'static str {
    match self {
      Self::World => "world",
      Self::WorldDcGroupType => "worlddcgrouptype",
      Self::ClassJob => "classjob",
      Self::PlaceName => "placename",
      Self::TerritoryType => "territorytype",
      Self::OnlineStatus => "onlinestatus",
      Self::ContentFinderCondition => "contentfindercondition"
    }
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct ColumnSpec {
  semantic_ordinal: usize,
  raw_ordinal: usize,
  offset: u16,
  data_type: ColumnDataType
}

// EXH stores columns in file order, while Lumina pairs semantic fields with
// columns ordered by (row byte offset, ExcelColumnDataType enum value). These
// tables are generated from the pinned columns.yml and the semantic field
// lists in excel-schema.md; raw_ordinal is retained so decoded rows can be
// reordered without changing physis' EXD parser.
struct SheetSpec {
  sheet: SheetId,
  expected: &'static [ColumnSpec],
  selected: &'static [usize]
}

const WORLD_SCHEMA: &[ColumnSpec] = &[
  ColumnSpec {
    semantic_ordinal: 0,
    raw_ordinal: 0,
    offset: 0,
    data_type: ColumnDataType::String
  },
  ColumnSpec {
    semantic_ordinal: 1,
    raw_ordinal: 1,
    offset: 4,
    data_type: ColumnDataType::String
  },
  ColumnSpec {
    semantic_ordinal: 2,
    raw_ordinal: 2,
    offset: 8,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 3,
    raw_ordinal: 3,
    offset: 9,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 4,
    raw_ordinal: 4,
    offset: 10,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 5,
    raw_ordinal: 6,
    offset: 11,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 6,
    raw_ordinal: 7,
    offset: 12,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 7,
    raw_ordinal: 5,
    offset: 13,
    data_type: ColumnDataType::PackedBool0
  },
  ColumnSpec {
    semantic_ordinal: 8,
    raw_ordinal: 8,
    offset: 13,
    data_type: ColumnDataType::PackedBool1
  }
];

const WORLD_DC_SCHEMA: &[ColumnSpec] = &[
  ColumnSpec {
    semantic_ordinal: 0,
    raw_ordinal: 0,
    offset: 0,
    data_type: ColumnDataType::String
  },
  ColumnSpec {
    semantic_ordinal: 1,
    raw_ordinal: 2,
    offset: 4,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 2,
    raw_ordinal: 1,
    offset: 6,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 3,
    raw_ordinal: 3,
    offset: 7,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 4,
    raw_ordinal: 4,
    offset: 8,
    data_type: ColumnDataType::PackedBool0
  }
];

const CLASS_JOB_SCHEMA: &[ColumnSpec] = &[
  ColumnSpec {
    semantic_ordinal: 0,
    raw_ordinal: 0,
    offset: 0,
    data_type: ColumnDataType::String
  },
  ColumnSpec {
    semantic_ordinal: 1,
    raw_ordinal: 1,
    offset: 4,
    data_type: ColumnDataType::String
  },
  ColumnSpec {
    semantic_ordinal: 2,
    raw_ordinal: 2,
    offset: 8,
    data_type: ColumnDataType::String
  },
  ColumnSpec {
    semantic_ordinal: 3,
    raw_ordinal: 50,
    offset: 12,
    data_type: ColumnDataType::PackedBool0
  },
  ColumnSpec {
    semantic_ordinal: 4,
    raw_ordinal: 30,
    offset: 16,
    data_type: ColumnDataType::String
  },
  ColumnSpec {
    semantic_ordinal: 5,
    raw_ordinal: 41,
    offset: 20,
    data_type: ColumnDataType::UInt32
  },
  ColumnSpec {
    semantic_ordinal: 6,
    raw_ordinal: 42,
    offset: 24,
    data_type: ColumnDataType::UInt32
  },
  ColumnSpec {
    semantic_ordinal: 7,
    raw_ordinal: 43,
    offset: 28,
    data_type: ColumnDataType::UInt32
  },
  ColumnSpec {
    semantic_ordinal: 8,
    raw_ordinal: 44,
    offset: 32,
    data_type: ColumnDataType::UInt32
  },
  ColumnSpec {
    semantic_ordinal: 9,
    raw_ordinal: 23,
    offset: 36,
    data_type: ColumnDataType::Int32
  },
  ColumnSpec {
    semantic_ordinal: 10,
    raw_ordinal: 24,
    offset: 40,
    data_type: ColumnDataType::Int32
  },
  ColumnSpec {
    semantic_ordinal: 11,
    raw_ordinal: 25,
    offset: 44,
    data_type: ColumnDataType::Int32
  },
  ColumnSpec {
    semantic_ordinal: 12,
    raw_ordinal: 31,
    offset: 48,
    data_type: ColumnDataType::Int32
  },
  ColumnSpec {
    semantic_ordinal: 13,
    raw_ordinal: 32,
    offset: 52,
    data_type: ColumnDataType::Int32
  },
  ColumnSpec {
    semantic_ordinal: 14,
    raw_ordinal: 9,
    offset: 56,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 15,
    raw_ordinal: 10,
    offset: 58,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 16,
    raw_ordinal: 11,
    offset: 60,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 17,
    raw_ordinal: 12,
    offset: 62,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 18,
    raw_ordinal: 13,
    offset: 64,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 19,
    raw_ordinal: 14,
    offset: 66,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 20,
    raw_ordinal: 15,
    offset: 68,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 21,
    raw_ordinal: 16,
    offset: 70,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 22,
    raw_ordinal: 17,
    offset: 72,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 23,
    raw_ordinal: 18,
    offset: 74,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 24,
    raw_ordinal: 19,
    offset: 76,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 25,
    raw_ordinal: 20,
    offset: 78,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 26,
    raw_ordinal: 21,
    offset: 80,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 27,
    raw_ordinal: 22,
    offset: 82,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 28,
    raw_ordinal: 37,
    offset: 84,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 29,
    raw_ordinal: 38,
    offset: 86,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 30,
    raw_ordinal: 39,
    offset: 88,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 31,
    raw_ordinal: 3,
    offset: 90,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 32,
    raw_ordinal: 6,
    offset: 91,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 33,
    raw_ordinal: 7,
    offset: 92,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 34,
    raw_ordinal: 26,
    offset: 93,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 35,
    raw_ordinal: 27,
    offset: 94,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 36,
    raw_ordinal: 28,
    offset: 95,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 37,
    raw_ordinal: 29,
    offset: 96,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 38,
    raw_ordinal: 33,
    offset: 97,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 39,
    raw_ordinal: 34,
    offset: 98,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 40,
    raw_ordinal: 36,
    offset: 99,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 41,
    raw_ordinal: 40,
    offset: 100,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 42,
    raw_ordinal: 45,
    offset: 101,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 43,
    raw_ordinal: 46,
    offset: 102,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 44,
    raw_ordinal: 47,
    offset: 103,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 45,
    raw_ordinal: 4,
    offset: 104,
    data_type: ColumnDataType::Int8
  },
  ColumnSpec {
    semantic_ordinal: 46,
    raw_ordinal: 5,
    offset: 105,
    data_type: ColumnDataType::Int8
  },
  ColumnSpec {
    semantic_ordinal: 47,
    raw_ordinal: 8,
    offset: 106,
    data_type: ColumnDataType::Int8
  },
  ColumnSpec {
    semantic_ordinal: 48,
    raw_ordinal: 35,
    offset: 107,
    data_type: ColumnDataType::Int8
  },
  ColumnSpec {
    semantic_ordinal: 49,
    raw_ordinal: 48,
    offset: 108,
    data_type: ColumnDataType::PackedBool0
  },
  ColumnSpec {
    semantic_ordinal: 50,
    raw_ordinal: 49,
    offset: 108,
    data_type: ColumnDataType::PackedBool1
  }
];

const PLACE_NAME_SCHEMA: &[ColumnSpec] = &[
  ColumnSpec {
    semantic_ordinal: 0,
    raw_ordinal: 0,
    offset: 0,
    data_type: ColumnDataType::String
  },
  ColumnSpec {
    semantic_ordinal: 1,
    raw_ordinal: 2,
    offset: 4,
    data_type: ColumnDataType::String
  },
  ColumnSpec {
    semantic_ordinal: 2,
    raw_ordinal: 8,
    offset: 8,
    data_type: ColumnDataType::String
  },
  ColumnSpec {
    semantic_ordinal: 3,
    raw_ordinal: 1,
    offset: 12,
    data_type: ColumnDataType::Int8
  },
  ColumnSpec {
    semantic_ordinal: 4,
    raw_ordinal: 3,
    offset: 13,
    data_type: ColumnDataType::Int8
  },
  ColumnSpec {
    semantic_ordinal: 5,
    raw_ordinal: 4,
    offset: 14,
    data_type: ColumnDataType::Int8
  },
  ColumnSpec {
    semantic_ordinal: 6,
    raw_ordinal: 5,
    offset: 15,
    data_type: ColumnDataType::Int8
  },
  ColumnSpec {
    semantic_ordinal: 7,
    raw_ordinal: 6,
    offset: 16,
    data_type: ColumnDataType::Int8
  },
  ColumnSpec {
    semantic_ordinal: 8,
    raw_ordinal: 7,
    offset: 17,
    data_type: ColumnDataType::Int8
  },
  ColumnSpec {
    semantic_ordinal: 9,
    raw_ordinal: 10,
    offset: 20,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 10,
    raw_ordinal: 9,
    offset: 22,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 11,
    raw_ordinal: 11,
    offset: 23,
    data_type: ColumnDataType::UInt8
  }
];

const TERRITORY_SCHEMA: &[ColumnSpec] = &[
  ColumnSpec {
    semantic_ordinal: 0,
    raw_ordinal: 0,
    offset: 0,
    data_type: ColumnDataType::String
  },
  ColumnSpec {
    semantic_ordinal: 1,
    raw_ordinal: 1,
    offset: 4,
    data_type: ColumnDataType::String
  },
  ColumnSpec {
    semantic_ordinal: 2,
    raw_ordinal: 22,
    offset: 8,
    data_type: ColumnDataType::UInt32
  },
  ColumnSpec {
    semantic_ordinal: 3,
    raw_ordinal: 20,
    offset: 12,
    data_type: ColumnDataType::Int32
  },
  ColumnSpec {
    semantic_ordinal: 4,
    raw_ordinal: 21,
    offset: 16,
    data_type: ColumnDataType::Int32
  },
  ColumnSpec {
    semantic_ordinal: 5,
    raw_ordinal: 24,
    offset: 20,
    data_type: ColumnDataType::Int32
  },
  ColumnSpec {
    semantic_ordinal: 6,
    raw_ordinal: 25,
    offset: 24,
    data_type: ColumnDataType::Int32
  },
  ColumnSpec {
    semantic_ordinal: 7,
    raw_ordinal: 3,
    offset: 28,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 8,
    raw_ordinal: 4,
    offset: 30,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 9,
    raw_ordinal: 5,
    offset: 32,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 10,
    raw_ordinal: 6,
    offset: 34,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 11,
    raw_ordinal: 10,
    offset: 36,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 12,
    raw_ordinal: 19,
    offset: 38,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 13,
    raw_ordinal: 23,
    offset: 40,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 14,
    raw_ordinal: 26,
    offset: 42,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 15,
    raw_ordinal: 43,
    offset: 44,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 16,
    raw_ordinal: 2,
    offset: 46,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 17,
    raw_ordinal: 7,
    offset: 47,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 18,
    raw_ordinal: 8,
    offset: 48,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 19,
    raw_ordinal: 9,
    offset: 49,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 20,
    raw_ordinal: 12,
    offset: 50,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 21,
    raw_ordinal: 14,
    offset: 51,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 22,
    raw_ordinal: 29,
    offset: 52,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 23,
    raw_ordinal: 30,
    offset: 53,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 24,
    raw_ordinal: 31,
    offset: 54,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 25,
    raw_ordinal: 32,
    offset: 55,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 26,
    raw_ordinal: 33,
    offset: 56,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 27,
    raw_ordinal: 36,
    offset: 57,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 28,
    raw_ordinal: 27,
    offset: 58,
    data_type: ColumnDataType::Int8
  },
  ColumnSpec {
    semantic_ordinal: 29,
    raw_ordinal: 11,
    offset: 59,
    data_type: ColumnDataType::PackedBool0
  },
  ColumnSpec {
    semantic_ordinal: 30,
    raw_ordinal: 13,
    offset: 59,
    data_type: ColumnDataType::PackedBool1
  },
  ColumnSpec {
    semantic_ordinal: 31,
    raw_ordinal: 15,
    offset: 59,
    data_type: ColumnDataType::PackedBool2
  },
  ColumnSpec {
    semantic_ordinal: 32,
    raw_ordinal: 16,
    offset: 59,
    data_type: ColumnDataType::PackedBool3
  },
  ColumnSpec {
    semantic_ordinal: 33,
    raw_ordinal: 17,
    offset: 59,
    data_type: ColumnDataType::PackedBool4
  },
  ColumnSpec {
    semantic_ordinal: 34,
    raw_ordinal: 18,
    offset: 59,
    data_type: ColumnDataType::PackedBool5
  },
  ColumnSpec {
    semantic_ordinal: 35,
    raw_ordinal: 28,
    offset: 59,
    data_type: ColumnDataType::PackedBool6
  },
  ColumnSpec {
    semantic_ordinal: 36,
    raw_ordinal: 34,
    offset: 59,
    data_type: ColumnDataType::PackedBool7
  },
  ColumnSpec {
    semantic_ordinal: 37,
    raw_ordinal: 35,
    offset: 60,
    data_type: ColumnDataType::PackedBool0
  },
  ColumnSpec {
    semantic_ordinal: 38,
    raw_ordinal: 37,
    offset: 60,
    data_type: ColumnDataType::PackedBool1
  },
  ColumnSpec {
    semantic_ordinal: 39,
    raw_ordinal: 38,
    offset: 60,
    data_type: ColumnDataType::PackedBool2
  },
  ColumnSpec {
    semantic_ordinal: 40,
    raw_ordinal: 39,
    offset: 60,
    data_type: ColumnDataType::PackedBool3
  },
  ColumnSpec {
    semantic_ordinal: 41,
    raw_ordinal: 40,
    offset: 60,
    data_type: ColumnDataType::PackedBool4
  },
  ColumnSpec {
    semantic_ordinal: 42,
    raw_ordinal: 41,
    offset: 60,
    data_type: ColumnDataType::PackedBool5
  },
  ColumnSpec {
    semantic_ordinal: 43,
    raw_ordinal: 42,
    offset: 60,
    data_type: ColumnDataType::PackedBool6
  },
  ColumnSpec {
    semantic_ordinal: 44,
    raw_ordinal: 44,
    offset: 60,
    data_type: ColumnDataType::PackedBool7
  },
  ColumnSpec {
    semantic_ordinal: 45,
    raw_ordinal: 45,
    offset: 61,
    data_type: ColumnDataType::PackedBool0
  }
];

const ONLINE_STATUS_SCHEMA: &[ColumnSpec] = &[
  ColumnSpec {
    semantic_ordinal: 0,
    raw_ordinal: 6,
    offset: 0,
    data_type: ColumnDataType::String
  },
  ColumnSpec {
    semantic_ordinal: 1,
    raw_ordinal: 4,
    offset: 4,
    data_type: ColumnDataType::UInt32
  },
  ColumnSpec {
    semantic_ordinal: 2,
    raw_ordinal: 5,
    offset: 8,
    data_type: ColumnDataType::Int32
  },
  ColumnSpec {
    semantic_ordinal: 3,
    raw_ordinal: 3,
    offset: 12,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 4,
    raw_ordinal: 0,
    offset: 13,
    data_type: ColumnDataType::PackedBool0
  },
  ColumnSpec {
    semantic_ordinal: 5,
    raw_ordinal: 1,
    offset: 13,
    data_type: ColumnDataType::PackedBool1
  },
  ColumnSpec {
    semantic_ordinal: 6,
    raw_ordinal: 2,
    offset: 13,
    data_type: ColumnDataType::PackedBool2
  }
];

const CONTENT_FINDER_SCHEMA: &[ColumnSpec] = &[
  ColumnSpec {
    semantic_ordinal: 0,
    raw_ordinal: 43,
    offset: 0,
    data_type: ColumnDataType::String
  },
  ColumnSpec {
    semantic_ordinal: 1,
    raw_ordinal: 44,
    offset: 4,
    data_type: ColumnDataType::String
  },
  ColumnSpec {
    semantic_ordinal: 2,
    raw_ordinal: 58,
    offset: 8,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 3,
    raw_ordinal: 59,
    offset: 9,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 4,
    raw_ordinal: 60,
    offset: 10,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 5,
    raw_ordinal: 61,
    offset: 11,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 6,
    raw_ordinal: 62,
    offset: 12,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 7,
    raw_ordinal: 63,
    offset: 13,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 8,
    raw_ordinal: 64,
    offset: 14,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 9,
    raw_ordinal: 65,
    offset: 15,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 10,
    raw_ordinal: 66,
    offset: 16,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 11,
    raw_ordinal: 67,
    offset: 17,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 12,
    raw_ordinal: 68,
    offset: 18,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 13,
    raw_ordinal: 69,
    offset: 19,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 14,
    raw_ordinal: 70,
    offset: 20,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 15,
    raw_ordinal: 71,
    offset: 21,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 16,
    raw_ordinal: 72,
    offset: 22,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 17,
    raw_ordinal: 73,
    offset: 23,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 18,
    raw_ordinal: 74,
    offset: 24,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 19,
    raw_ordinal: 75,
    offset: 25,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 20,
    raw_ordinal: 76,
    offset: 26,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 21,
    raw_ordinal: 77,
    offset: 27,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 22,
    raw_ordinal: 78,
    offset: 28,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 23,
    raw_ordinal: 79,
    offset: 29,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 24,
    raw_ordinal: 80,
    offset: 30,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 25,
    raw_ordinal: 81,
    offset: 31,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 26,
    raw_ordinal: 82,
    offset: 32,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 27,
    raw_ordinal: 83,
    offset: 33,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 28,
    raw_ordinal: 84,
    offset: 34,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 29,
    raw_ordinal: 85,
    offset: 35,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 30,
    raw_ordinal: 86,
    offset: 36,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 31,
    raw_ordinal: 87,
    offset: 37,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 32,
    raw_ordinal: 88,
    offset: 38,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 33,
    raw_ordinal: 89,
    offset: 39,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 34,
    raw_ordinal: 90,
    offset: 40,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 35,
    raw_ordinal: 91,
    offset: 41,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 36,
    raw_ordinal: 92,
    offset: 42,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 37,
    raw_ordinal: 93,
    offset: 43,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 38,
    raw_ordinal: 94,
    offset: 44,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 39,
    raw_ordinal: 95,
    offset: 45,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 40,
    raw_ordinal: 96,
    offset: 46,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 41,
    raw_ordinal: 97,
    offset: 47,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 42,
    raw_ordinal: 98,
    offset: 48,
    data_type: ColumnDataType::Bool
  },
  ColumnSpec {
    semantic_ordinal: 43,
    raw_ordinal: 0,
    offset: 52,
    data_type: ColumnDataType::String
  },
  ColumnSpec {
    semantic_ordinal: 44,
    raw_ordinal: 7,
    offset: 56,
    data_type: ColumnDataType::UInt32
  },
  ColumnSpec {
    semantic_ordinal: 45,
    raw_ordinal: 8,
    offset: 60,
    data_type: ColumnDataType::UInt32
  },
  ColumnSpec {
    semantic_ordinal: 46,
    raw_ordinal: 14,
    offset: 64,
    data_type: ColumnDataType::UInt32
  },
  ColumnSpec {
    semantic_ordinal: 47,
    raw_ordinal: 16,
    offset: 68,
    data_type: ColumnDataType::UInt32
  },
  ColumnSpec {
    semantic_ordinal: 48,
    raw_ordinal: 47,
    offset: 72,
    data_type: ColumnDataType::UInt32
  },
  ColumnSpec {
    semantic_ordinal: 49,
    raw_ordinal: 48,
    offset: 76,
    data_type: ColumnDataType::UInt32
  },
  ColumnSpec {
    semantic_ordinal: 50,
    raw_ordinal: 50,
    offset: 80,
    data_type: ColumnDataType::UInt32
  },
  ColumnSpec {
    semantic_ordinal: 51,
    raw_ordinal: 51,
    offset: 84,
    data_type: ColumnDataType::UInt32
  },
  ColumnSpec {
    semantic_ordinal: 52,
    raw_ordinal: 53,
    offset: 88,
    data_type: ColumnDataType::Int32
  },
  ColumnSpec {
    semantic_ordinal: 53,
    raw_ordinal: 56,
    offset: 92,
    data_type: ColumnDataType::Int32
  },
  ColumnSpec {
    semantic_ordinal: 54,
    raw_ordinal: 1,
    offset: 96,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 55,
    raw_ordinal: 3,
    offset: 98,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 56,
    raw_ordinal: 19,
    offset: 100,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 57,
    raw_ordinal: 20,
    offset: 102,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 58,
    raw_ordinal: 49,
    offset: 104,
    data_type: ColumnDataType::UInt16
  },
  ColumnSpec {
    semantic_ordinal: 59,
    raw_ordinal: 2,
    offset: 106,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 60,
    raw_ordinal: 6,
    offset: 107,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 61,
    raw_ordinal: 9,
    offset: 108,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 62,
    raw_ordinal: 10,
    offset: 109,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 63,
    raw_ordinal: 11,
    offset: 110,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 64,
    raw_ordinal: 12,
    offset: 111,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 65,
    raw_ordinal: 13,
    offset: 112,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 66,
    raw_ordinal: 15,
    offset: 113,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 67,
    raw_ordinal: 17,
    offset: 114,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 68,
    raw_ordinal: 18,
    offset: 115,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 69,
    raw_ordinal: 30,
    offset: 116,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 70,
    raw_ordinal: 35,
    offset: 117,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 71,
    raw_ordinal: 45,
    offset: 118,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 72,
    raw_ordinal: 46,
    offset: 119,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 73,
    raw_ordinal: 57,
    offset: 120,
    data_type: ColumnDataType::UInt8
  },
  ColumnSpec {
    semantic_ordinal: 74,
    raw_ordinal: 52,
    offset: 121,
    data_type: ColumnDataType::Int8
  },
  ColumnSpec {
    semantic_ordinal: 75,
    raw_ordinal: 4,
    offset: 122,
    data_type: ColumnDataType::PackedBool0
  },
  ColumnSpec {
    semantic_ordinal: 76,
    raw_ordinal: 5,
    offset: 122,
    data_type: ColumnDataType::PackedBool1
  },
  ColumnSpec {
    semantic_ordinal: 77,
    raw_ordinal: 21,
    offset: 122,
    data_type: ColumnDataType::PackedBool2
  },
  ColumnSpec {
    semantic_ordinal: 78,
    raw_ordinal: 22,
    offset: 122,
    data_type: ColumnDataType::PackedBool3
  },
  ColumnSpec {
    semantic_ordinal: 79,
    raw_ordinal: 23,
    offset: 122,
    data_type: ColumnDataType::PackedBool4
  },
  ColumnSpec {
    semantic_ordinal: 80,
    raw_ordinal: 24,
    offset: 122,
    data_type: ColumnDataType::PackedBool5
  },
  ColumnSpec {
    semantic_ordinal: 81,
    raw_ordinal: 25,
    offset: 122,
    data_type: ColumnDataType::PackedBool6
  },
  ColumnSpec {
    semantic_ordinal: 82,
    raw_ordinal: 26,
    offset: 122,
    data_type: ColumnDataType::PackedBool7
  },
  ColumnSpec {
    semantic_ordinal: 83,
    raw_ordinal: 27,
    offset: 123,
    data_type: ColumnDataType::PackedBool0
  },
  ColumnSpec {
    semantic_ordinal: 84,
    raw_ordinal: 28,
    offset: 123,
    data_type: ColumnDataType::PackedBool1
  },
  ColumnSpec {
    semantic_ordinal: 85,
    raw_ordinal: 29,
    offset: 123,
    data_type: ColumnDataType::PackedBool2
  },
  ColumnSpec {
    semantic_ordinal: 86,
    raw_ordinal: 31,
    offset: 123,
    data_type: ColumnDataType::PackedBool3
  },
  ColumnSpec {
    semantic_ordinal: 87,
    raw_ordinal: 32,
    offset: 123,
    data_type: ColumnDataType::PackedBool4
  },
  ColumnSpec {
    semantic_ordinal: 88,
    raw_ordinal: 33,
    offset: 123,
    data_type: ColumnDataType::PackedBool5
  },
  ColumnSpec {
    semantic_ordinal: 89,
    raw_ordinal: 34,
    offset: 123,
    data_type: ColumnDataType::PackedBool6
  },
  ColumnSpec {
    semantic_ordinal: 90,
    raw_ordinal: 36,
    offset: 123,
    data_type: ColumnDataType::PackedBool7
  },
  ColumnSpec {
    semantic_ordinal: 91,
    raw_ordinal: 37,
    offset: 124,
    data_type: ColumnDataType::PackedBool0
  },
  ColumnSpec {
    semantic_ordinal: 92,
    raw_ordinal: 38,
    offset: 124,
    data_type: ColumnDataType::PackedBool1
  },
  ColumnSpec {
    semantic_ordinal: 93,
    raw_ordinal: 39,
    offset: 124,
    data_type: ColumnDataType::PackedBool2
  },
  ColumnSpec {
    semantic_ordinal: 94,
    raw_ordinal: 40,
    offset: 124,
    data_type: ColumnDataType::PackedBool3
  },
  ColumnSpec {
    semantic_ordinal: 95,
    raw_ordinal: 41,
    offset: 124,
    data_type: ColumnDataType::PackedBool4
  },
  ColumnSpec {
    semantic_ordinal: 96,
    raw_ordinal: 42,
    offset: 124,
    data_type: ColumnDataType::PackedBool5
  },
  ColumnSpec {
    semantic_ordinal: 97,
    raw_ordinal: 54,
    offset: 124,
    data_type: ColumnDataType::PackedBool6
  },
  ColumnSpec {
    semantic_ordinal: 98,
    raw_ordinal: 55,
    offset: 124,
    data_type: ColumnDataType::PackedBool7
  }
];

const SCHEMAS: &[SheetSpec] = &[
  SheetSpec {
    sheet: SheetId::World,
    expected: WORLD_SCHEMA,
    selected: &[1, 2]
  },
  SheetSpec {
    sheet: SheetId::WorldDcGroupType,
    expected: WORLD_DC_SCHEMA,
    selected: &[0]
  },
  SheetSpec {
    sheet: SheetId::ClassJob,
    expected: CLASS_JOB_SCHEMA,
    selected: &[0, 1]
  },
  SheetSpec {
    sheet: SheetId::PlaceName,
    expected: PLACE_NAME_SCHEMA,
    selected: &[0]
  },
  SheetSpec {
    sheet: SheetId::TerritoryType,
    expected: TERRITORY_SCHEMA,
    selected: &[0, 9, 17]
  },
  SheetSpec {
    sheet: SheetId::OnlineStatus,
    expected: ONLINE_STATUS_SCHEMA,
    selected: &[0]
  },
  SheetSpec {
    sheet: SheetId::ContentFinderCondition,
    expected: CONTENT_FINDER_SCHEMA,
    selected: &[0, 50, 51, 64, 71]
  }
];

fn schema(sheet: SheetId) -> &'static SheetSpec {
  SCHEMAS
    .iter()
    .find(|spec| spec.sheet == sheet)
    .expect("schema table is complete")
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GameDataError {
  InvalidGameDirectory,
  UnsupportedLanguage {
    sheet: &'static str,
    language: Language
  },
  UnsupportedField {
    sheet: &'static str,
    field: &'static str,
    detail: &'static str
  },
  MissingSheet {
    sheet: &'static str
  },
  SchemaMismatch {
    sheet: &'static str,
    detail: String
  },
  RowUnavailable {
    sheet: &'static str,
    row_id: u32
  },
  Malformed {
    sheet: &'static str,
    detail: String
  },
  WrongField {
    sheet: &'static str,
    ordinal: usize,
    expected: &'static str
  }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorldInfo {
  pub id: u32,
  pub name: String,
  pub data_center_id: u32,
  pub data_center_name: String
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClassJobInfo {
  pub id: u32,
  pub name: String,
  pub abbreviation: String
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TerritoryInfo {
  pub id: u32,
  pub name: String,
  pub place_name: String,
  pub loading_image_id: u32
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OnlineStatusInfo {
  pub id: u32,
  pub name: String
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContentFinderConditionInfo {
  pub id: u32,
  pub name: String,
  pub content_type_id: u32,
  pub image_id: u32,
  pub icon_id: u32,
  pub party_capacity: u32
}

#[derive(Clone, Debug)]
struct CachedRow {
  columns: Vec<FieldValue>
}

#[derive(Clone, Debug)]
enum FieldValue {
  Text(String),
  U8(u8),
  U32(u32)
}

#[derive(Clone, Debug)]
struct Metadata {
  header: EXH,
  semantic_to_raw: Vec<usize>,
  language: Language
}

/// A caller-owned provider.  Keep this on the worker thread; all public reads
/// are synchronous and never perform a scan beyond the requested row.
pub struct GameData<R = SqPackResource> {
  resource: R,
  language: Language,
  metadata: HashMap<SheetId, Metadata>,
  rows: HashMap<(SheetId, u32), CachedRow>,
  row_order: VecDeque<(SheetId, u32)>,
  row_cache_limit: usize
}

impl GameData<SqPackResource> {
  /// Opens the exact caller-supplied `game/` directory and language.
  pub fn open(game_directory: impl AsRef<Path>, language: Language) -> Result<Self, GameDataError> {
    let path = game_directory.as_ref();
    if !path.is_dir() {
      return Err(GameDataError::InvalidGameDirectory);
    }
    let path = path.to_str().ok_or(GameDataError::InvalidGameDirectory)?;
    let resource = catch_unwind(AssertUnwindSafe(|| SqPackResource::from_existing(path)))
      .map_err(|_| GameDataError::InvalidGameDirectory)?;
    Ok(Self {
      resource,
      language,
      metadata: HashMap::new(),
      rows: HashMap::new(),
      row_order: VecDeque::new(),
      row_cache_limit: DEFAULT_ROW_CACHE_LIMIT
    })
  }
}

impl<R: Resource> GameData<R> {
  #[cfg(test)]
  fn from_resource(resource: R, language: Language) -> Self {
    Self {
      resource,
      language,
      metadata: HashMap::new(),
      rows: HashMap::new(),
      row_order: VecDeque::new(),
      row_cache_limit: DEFAULT_ROW_CACHE_LIMIT
    }
  }

  pub fn with_row_cache_limit(mut self, limit: usize) -> Result<Self, GameDataError> {
    if limit == 0 {
      return Err(GameDataError::Malformed {
        sheet: "provider",
        detail: "row cache limit must be non-zero".into()
      });
    }
    self.row_cache_limit = limit;
    Ok(self)
  }

  pub fn world(&mut self, id: u32) -> Result<Option<WorldInfo>, GameDataError> {
    let row = match self.row(SheetId::World, id)? {
      Some(row) => row,
      None => return Ok(None)
    };
    let dc_id = u32::from(field_u8(&row, 2, SheetId::World)?);
    let dc_row = self
      .row(SheetId::WorldDcGroupType, dc_id)?
      .ok_or(GameDataError::RowUnavailable {
        sheet: SheetId::WorldDcGroupType.name(),
        row_id: dc_id
      })?;
    Ok(Some(WorldInfo {
      id,
      name: field_text(&row, 1, SheetId::World)?,
      data_center_id: dc_id,
      data_center_name: field_text(&dc_row, 0, SheetId::WorldDcGroupType)?
    }))
  }

  pub fn class_job(&mut self, id: u32) -> Result<Option<ClassJobInfo>, GameDataError> {
    let Some(row) = self.row(SheetId::ClassJob, id)? else {
      return Ok(None);
    };
    Ok(Some(ClassJobInfo {
      id,
      name: field_text(&row, 0, SheetId::ClassJob)?,
      abbreviation: field_text(&row, 1, SheetId::ClassJob)?
    }))
  }

  pub fn territory(&mut self, id: u32) -> Result<Option<TerritoryInfo>, GameDataError> {
    let Some(row) = self.row(SheetId::TerritoryType, id)? else {
      return Ok(None);
    };
    let place_name_id = u32::from(field_u16(&row, 9, SheetId::TerritoryType)?);
    let place_name = self
      .row(SheetId::PlaceName, place_name_id)?
      .ok_or(GameDataError::RowUnavailable {
        sheet: SheetId::PlaceName.name(),
        row_id: place_name_id
      })?;
    Ok(Some(TerritoryInfo {
      id,
      name: field_text(&row, 0, SheetId::TerritoryType)?,
      place_name: field_text(&place_name, 0, SheetId::PlaceName)?,
      loading_image_id: u32::from(field_u8(&row, 17, SheetId::TerritoryType)?)
    }))
  }

  pub fn online_status(&mut self, id: u32) -> Result<Option<OnlineStatusInfo>, GameDataError> {
    let Some(row) = self.row(SheetId::OnlineStatus, id)? else {
      return Ok(None);
    };
    Ok(Some(OnlineStatusInfo {
      id,
      name: field_text(&row, 0, SheetId::OnlineStatus)?
    }))
  }

  pub fn content_finder_condition(&mut self, id: u32) -> Result<Option<ContentFinderConditionInfo>, GameDataError> {
    let Some(row) = self.row(SheetId::ContentFinderCondition, id)? else {
      return Ok(None);
    };
    Ok(Some(ContentFinderConditionInfo {
      id,
      name: field_text(&row, 0, SheetId::ContentFinderCondition)?,
      content_type_id: u32::from(field_u8(&row, 71, SheetId::ContentFinderCondition)?),
      image_id: field_u32(&row, 50, SheetId::ContentFinderCondition)?,
      icon_id: field_u32(&row, 51, SheetId::ContentFinderCondition)?,
      party_capacity: u32::from(field_u8(&row, 64, SheetId::ContentFinderCondition)?)
    }))
  }

  fn metadata(&mut self, sheet: SheetId) -> Result<&Metadata, GameDataError> {
    if !self.metadata.contains_key(&sheet) {
      let header = parse_header(&mut self.resource, sheet)?;
      let semantic_to_raw = validate_schema(sheet, &header)?;
      let language = if header.languages.contains(&self.language) {
        self.language
      } else if header.languages.contains(&Language::None) {
        Language::None
      } else {
        return Err(GameDataError::UnsupportedLanguage {
          sheet: sheet.name(),
          language: self.language
        });
      };
      self.metadata.insert(
        sheet,
        Metadata {
          header,
          semantic_to_raw,
          language
        }
      );
    }
    Ok(self.metadata.get(&sheet).expect("inserted metadata"))
  }

  fn row(&mut self, sheet: SheetId, id: u32) -> Result<Option<Vec<FieldValue>>, GameDataError> {
    if let Some(cached) = self.rows.get(&(sheet, id)) {
      return Ok(Some(cached.columns.clone()));
    }
    let metadata = self.metadata(sheet)?.clone();
    let selected = select_page(&metadata.header, id)?;
    let parsed = catch_unwind(AssertUnwindSafe(|| {
      generic_read_excel_sheet(&mut self.resource, &selected, sheet.resource_name(), metadata.language)
    }))
    .map_err(|_| GameDataError::Malformed {
      sheet: sheet.name(),
      detail: "physis panicked while decoding EXD".into()
    })?
    .map_err(|_| GameDataError::MissingSheet { sheet: sheet.name() })?;
    let Some(row) = parsed.row(id) else { return Ok(None) };
    let raw_columns: Vec<_> = row.columns.iter().map(field_value).collect();
    let columns = metadata
      .semantic_to_raw
      .iter()
      .map(|raw| raw_columns[*raw].clone())
      .collect();
    let cached = CachedRow { columns };
    let values = cached.columns.clone();
    self.rows.insert((sheet, id), cached);
    self.row_order.push_back((sheet, id));
    while self.rows.len() > self.row_cache_limit {
      if let Some(old) = self.row_order.pop_front() {
        self.rows.remove(&old);
      } else {
        break;
      }
    }
    Ok(Some(values))
  }
}

fn parse_header(resource: &mut impl Resource, sheet: SheetId) -> Result<EXH, GameDataError> {
  catch_unwind(AssertUnwindSafe(|| {
    generic_read_excel_sheet_header(resource, sheet.name())
  }))
  .map_err(|_| GameDataError::Malformed {
    sheet: sheet.name(),
    detail: "physis panicked while decoding EXH".into()
  })?
  .map_err(|_| GameDataError::MissingSheet { sheet: sheet.name() })
}

fn validate_schema(sheet: SheetId, header: &EXH) -> Result<Vec<usize>, GameDataError> {
  let spec = schema(sheet);
  if header.column_definitions.len() != spec.expected.len() {
    return Err(GameDataError::SchemaMismatch {
      sheet: sheet.name(),
      detail: format!(
        "expected {} columns, got {}",
        spec.expected.len(),
        header.column_definitions.len()
      )
    });
  }
  let mut actual: Vec<_> = header.column_definitions.iter().copied().enumerate().collect();
  actual.sort_by_key(|(raw, column)| (column.offset, column.data_type as u16, *raw));
  for pair in actual.windows(2) {
    if pair[0].1.offset == pair[1].1.offset && pair[0].1.data_type == pair[1].1.data_type {
      return Err(GameDataError::SchemaMismatch {
        sheet: sheet.name(),
        detail: format!(
          "ambiguous duplicate {:?}@{} columns",
          pair[0].1.data_type, pair[0].1.offset
        )
      });
    }
  }
  for (semantic, expected) in spec.expected.iter().enumerate() {
    let Some((raw, column)) = actual.get(semantic) else {
      return Err(GameDataError::SchemaMismatch {
        sheet: sheet.name(),
        detail: format!("missing semantic column {semantic}")
      });
    };
    if expected.semantic_ordinal != semantic ||
      column.offset != expected.offset ||
      column.data_type != expected.data_type
    {
      return Err(GameDataError::SchemaMismatch {
        sheet: sheet.name(),
        detail: format!(
          "semantic column {} expected raw {} {:?}@{}, got raw {} {:?}@{}",
          semantic, expected.raw_ordinal, expected.data_type, expected.offset, raw, column.data_type, column.offset
        )
      });
    }
  }
  if spec.selected.iter().any(|ordinal| *ordinal >= spec.expected.len()) {
    return Err(GameDataError::SchemaMismatch {
      sheet: sheet.name(),
      detail: "selected semantic ordinal is outside schema".into()
    });
  }
  Ok(actual.into_iter().map(|(raw, _)| raw).collect())
}

fn select_page(header: &EXH, row_id: u32) -> Result<EXH, GameDataError> {
  let mut selected = None;
  let mut ranges = Vec::with_capacity(header.pages.len());
  for page in &header.pages {
    let end = page
      .start_id
      .checked_add(page.row_count)
      .ok_or(GameDataError::Malformed {
        sheet: "EXH",
        detail: "page range overflows".into()
      })?;
    if ranges
      .iter()
      .any(|(start, prior_end)| page.start_id < *prior_end && *start < end)
    {
      return Err(GameDataError::SchemaMismatch {
        sheet: "EXH",
        detail: "overlapping page ranges".into()
      });
    }
    ranges.push((page.start_id, end));
    if row_id >= page.start_id && row_id < end {
      if selected.is_some() {
        return Err(GameDataError::SchemaMismatch {
          sheet: "EXH",
          detail: "ambiguous row page".into()
        });
      }
      selected = Some(*page);
    }
  }
  let page = selected.ok_or(GameDataError::RowUnavailable { sheet: "EXH", row_id })?;
  let mut narrowed = header.clone();
  narrowed.pages = vec![page];
  let mut bytes = narrowed
    .write_to_buffer(Platform::Win32)
    .map_err(|_| GameDataError::Malformed {
      sheet: "EXH",
      detail: "cannot serialize selected page".into()
    })?;
  if bytes.len() < 12 || &bytes[..4] != b"EXHF" {
    return Err(GameDataError::Malformed {
      sheet: "EXH",
      detail: "serialized header is invalid".into()
    });
  }
  bytes[10..12].copy_from_slice(&1u16.to_be_bytes());
  EXH::from_existing(Platform::Win32, &bytes).map_err(|_| GameDataError::Malformed {
    sheet: "EXH",
    detail: "selected header cannot be reparsed".into()
  })
}

fn field_value(field: &Field) -> FieldValue {
  match field {
    Field::String(value) => FieldValue::Text(strip_sestring(&value.to_string())),
    Field::UInt8(value) => FieldValue::U8(*value),
    Field::UInt16(value) => FieldValue::U32(u32::from(*value)),
    Field::UInt32(value) => FieldValue::U32(*value),
    _ => FieldValue::U32(0)
  }
}

fn strip_sestring(value: &str) -> String {
  let mut output = String::with_capacity(value.len());
  let mut rest = value;
  while let Some(start) = rest.find("<?:") {
    output.push_str(&rest[..start]);
    let Some(end) = rest[start..].find('>') else {
      rest = "";
      break;
    };
    rest = &rest[start + end + 1..];
  }
  output.push_str(rest);
  output.chars().filter(|character| !character.is_control()).collect()
}

fn field_text(row: &[FieldValue], ordinal: usize, sheet: SheetId) -> Result<String, GameDataError> {
  match row.get(ordinal) {
    Some(FieldValue::Text(value)) => Ok(value.clone()),
    _ => Err(GameDataError::WrongField {
      sheet: sheet.name(),
      ordinal,
      expected: "text"
    })
  }
}

fn field_u8(row: &[FieldValue], ordinal: usize, sheet: SheetId) -> Result<u8, GameDataError> {
  match row.get(ordinal) {
    Some(FieldValue::U8(value)) => Ok(*value),
    _ => Err(GameDataError::WrongField {
      sheet: sheet.name(),
      ordinal,
      expected: "u8"
    })
  }
}

fn field_u16(row: &[FieldValue], ordinal: usize, sheet: SheetId) -> Result<u16, GameDataError> {
  match row.get(ordinal) {
    Some(FieldValue::U32(value)) if *value <= u16::MAX as u32 => Ok(*value as u16),
    _ => Err(GameDataError::WrongField {
      sheet: sheet.name(),
      ordinal,
      expected: "u16"
    })
  }
}

fn field_u32(row: &[FieldValue], ordinal: usize, sheet: SheetId) -> Result<u32, GameDataError> {
  match row.get(ordinal) {
    Some(FieldValue::U32(value)) => Ok(*value),
    _ => Err(GameDataError::WrongField {
      sheet: sheet.name(),
      ordinal,
      expected: "u32"
    })
  }
}

#[cfg(test)]
mod tests;
