#!/usr/bin/env python3
"""Emit the bounded, offline FFXIV 3.3 Addon candidate.

The two input documents are evidence, not a general schema description.  This
emitter therefore accepts one reviewed identity and one reviewed physical
column only.  In particular, the positive row is never copied into the Rust
source: the generated accessor reads ordinal zero from its caller's row.
"""

from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import re
import sys
from typing import Any


class EmitError(RuntimeError):
  """The supplied evidence is outside the Addon pilot contract."""


SAPPHIRE_FORMAT = "ffxiv-33-sapphire-addon-v1"
PROBE_FORMAT = "ffxiv-33-addon-exh-probe-v1"
DESCRIPTOR_FORMAT = "ffxiv-33-addon-descriptor-v1"
SAPPHIRE_COMMIT = "151c4dc15f0e43436ed96c79ed36aa7ebc404a5d"
SOURCE_SHA256 = "3a0d53001ee69e658857c29e1b98a5e17d86ccd4425e8aef04020efa5f91974f"
ARCHIVE_VERSION = "2016.07.05.0000.0001"
LICENSE = "AGPL-3.0"
SCOPE = "Addon-only offline candidate"
NOT_FULL_BUNDLE = "Addon-only offline candidate; not a full 3.3 bundle"
RAW_EXTRACTION_METHOD = (
  "direct EXDF parse: row definition -> row payload -> big-endian String offset -> NUL-terminated bytes"
)
SHA256 = re.compile(r"[0-9a-f]{64}\Z")
HEX = re.compile(r"[0-9a-f]*\Z")


def _object_pairs(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
  result: dict[str, Any] = {}
  for key, value in pairs:
    if key in result:
      raise EmitError(f"duplicate JSON key: {key}")
    result[key] = value
  return result


def _reject_constant(value: str) -> None:
  raise EmitError(f"non-finite JSON number is not allowed: {value}")


def load_json(path: Path) -> tuple[dict[str, Any], bytes]:
  try:
    data = path.read_bytes()
  except OSError as error:
    raise EmitError(f"cannot read {path}: {error}") from error
  try:
    text = data.decode("utf-8")
    value = json.loads(
      text,
      object_pairs_hook=_object_pairs,
      parse_constant=_reject_constant,
    )
  except (UnicodeDecodeError, json.JSONDecodeError) as error:
    raise EmitError(f"invalid JSON in {path}: {error}") from error
  if not isinstance(value, dict):
    raise EmitError(f"JSON root must be an object: {path}")
  return value, data


def _keys(value: dict[str, Any], expected: set[str], label: str) -> None:
  actual = set(value)
  if actual != expected:
    missing = sorted(expected - actual)
    extra = sorted(actual - expected)
    details: list[str] = []
    if missing:
      details.append(f"missing {', '.join(missing)}")
    if extra:
      details.append(f"extra {', '.join(extra)}")
    raise EmitError(f"{label} has invalid keys ({'; '.join(details)})")


def _string(value: Any, label: str, *, nonempty: bool = True) -> str:
  if not isinstance(value, str) or (nonempty and not value):
    raise EmitError(f"{label} must be a {'non-empty ' if nonempty else ''}string")
  return value


def _integer(value: Any, label: str, *, minimum: int | None = None) -> int:
  if isinstance(value, bool) or not isinstance(value, int):
    raise EmitError(f"{label} must be an integer")
  if minimum is not None and value < minimum:
    raise EmitError(f"{label} must be >= {minimum}")
  return value


def _exact(value: Any, expected: Any, label: str) -> None:
  if type(value) is not type(expected) or value != expected:
    raise EmitError(f"{label} must be {expected!r}")


def _hash(value: Any, label: str) -> str:
  value = _string(value, label)
  if not SHA256.fullmatch(value):
    raise EmitError(f"{label} must be a lowercase SHA-256 hex digest")
  return value


def validate_sapphire(document: dict[str, Any]) -> str:
  _keys(
    document,
    {"format", "provenance", "scope", "selected", "source_sha256", "unselected_cpp_struct_declarations"},
    "Sapphire metadata",
  )
  _exact(document["format"], SAPPHIRE_FORMAT, "Sapphire format")
  _exact(document["scope"], SCOPE, "Sapphire scope")
  source_sha256 = _hash(document["source_sha256"], "Sapphire source_sha256")
  _exact(source_sha256, SOURCE_SHA256, "Sapphire source_sha256")

  provenance = document["provenance"]
  if not isinstance(provenance, dict):
    raise EmitError("Sapphire provenance must be an object")
  _keys(provenance, {"license", "note", "sapphire_commit", "status"}, "Sapphire provenance")
  _exact(provenance["license"], LICENSE, "Sapphire license")
  _exact(provenance["sapphire_commit"], SAPPHIRE_COMMIT, "Sapphire commit")
  _exact(provenance["status"], "verified", "Sapphire provenance status")
  _exact(
    provenance["note"],
    "This metadata does not imply the full schema or game authorization.",
    "Sapphire provenance note",
  )

  selected = document["selected"]
  if not isinstance(selected, dict):
    raise EmitError("Sapphire selected must be an object")
  _keys(selected, {"Addon", "AddonTextStruct"}, "Sapphire selected")
  for name, field_path in (("Addon", "Text.Text"), ("AddonTextStruct", "Text")):
    item = selected[name]
    if not isinstance(item, dict):
      raise EmitError(f"Sapphire selected.{name} must be an object")
    _keys(item, {"field_path", "kind"}, f"Sapphire selected.{name}")
    _exact(item["field_path"], field_path, f"Sapphire selected.{name}.field_path")
    _exact(item["kind"], "string-offset", f"Sapphire selected.{name}.kind")

  unselected = document["unselected_cpp_struct_declarations"]
  if not isinstance(unselected, dict):
    raise EmitError("Sapphire unselected declarations must be an object")
  _keys(unselected, {"count", "status"}, "Sapphire unselected declarations")
  _exact(unselected["count"], 455, "Sapphire unselected declaration count")
  _exact(unselected["status"], "NOT validated", "Sapphire unselected declaration status")
  return source_sha256


def _validate_raw(raw: Any, positive_text: str, row_size: int) -> None:
  if not isinstance(raw, dict):
    raise EmitError("probe raw must be an object")
  _keys(
    raw,
    {
      "row_definition_offset",
      "row_data_offset",
      "structured_row_offset",
      "row_data_size",
      "row_count",
      "string_offset",
      "string_data_offset",
      "string_bytes_hex",
    },
    "probe raw",
  )
  for name in (
    "row_definition_offset",
    "row_data_offset",
    "structured_row_offset",
    "row_data_size",
    "row_count",
    "string_offset",
    "string_data_offset",
  ):
    _integer(raw[name], f"probe raw.{name}", minimum=0)
  _integer(raw["row_data_size"], "probe raw.row_data_size", minimum=row_size)
  _integer(raw["row_count"], "probe raw.row_count", minimum=1)
  string_bytes_hex = _string(raw["string_bytes_hex"], "probe raw.string_bytes_hex")
  if not HEX.fullmatch(string_bytes_hex) or len(string_bytes_hex) % 2 or not string_bytes_hex.endswith("00"):
    raise EmitError("probe raw.string_bytes_hex must be lowercase NUL-terminated hex")
  try:
    decoded = bytes.fromhex(string_bytes_hex[:-2]).decode("utf-8")
  except (ValueError, UnicodeDecodeError) as error:
    raise EmitError("probe raw.string_bytes_hex must contain UTF-8 before its NUL") from error
  if decoded != positive_text:
    raise EmitError("probe raw string bytes disagree with positive_english_addon")


def validate_probe(document: dict[str, Any]) -> None:
  _keys(
    document,
    {
      "format",
      "archive_version",
      "row_size",
      "row_kind",
      "columns",
      "positive_row_id",
      "positive_english_addon",
      "exh_path",
      "exd_path",
      "raw_field_hex",
      "raw_extraction_method",
      "game_root",
      "archive_repository",
      "archive_category",
      "sheet",
      "languages",
      "page_start_id",
      "page_row_count",
      "rows_examined",
      "verification_scope",
      "raw",
    },
    "probe",
  )
  _exact(document["format"], PROBE_FORMAT, "probe format")
  _exact(document["archive_version"], ARCHIVE_VERSION, "probe archive_version")
  _exact(document["row_kind"], "Default", "probe row_kind")
  row_size = _integer(document["row_size"], "probe row_size", minimum=1)
  if row_size != 4:
    raise EmitError("probe row_size must be 4 for the reviewed Addon layout")
  _exact(document["positive_row_id"], 1, "probe positive_row_id")
  positive_text = _string(document["positive_english_addon"], "probe positive_english_addon")
  _exact(positive_text, "OK", "probe positive_english_addon")
  _exact(document["exh_path"], "exd/Addon.exh", "probe exh_path")
  _exact(document["exd_path"], "exd/Addon_0_en.exd", "probe exd_path")
  _exact(document["raw_field_hex"], "00000000", "probe raw_field_hex")
  _exact(document["raw_extraction_method"], RAW_EXTRACTION_METHOD, "probe raw_extraction_method")
  _string(document["game_root"], "probe game_root")
  _exact(document["archive_repository"], "ffxiv", "probe archive_repository")
  _exact(document["archive_category"], "exd", "probe archive_category")
  _exact(document["sheet"], "Addon", "probe sheet")

  languages = document["languages"]
  if not isinstance(languages, list) or any(isinstance(item, bool) or not isinstance(item, int) for item in languages):
    raise EmitError("probe languages must be an integer array")
  if languages != [1, 2, 3, 4, 5, 7]:
    raise EmitError("probe languages do not match the reviewed Addon evidence")
  _integer(document["page_start_id"], "probe page_start_id", minimum=0)
  _integer(document["page_row_count"], "probe page_row_count", minimum=1)
  _integer(document["rows_examined"], "probe rows_examined", minimum=1)
  _exact(
    document["verification_scope"],
    "offline physical EXH/EXD probe; not a generated accessor test",
    "probe verification_scope",
  )

  columns = document["columns"]
  if not isinstance(columns, list) or len(columns) != 1:
    raise EmitError("probe columns must contain exactly one physical column")
  column = columns[0]
  if not isinstance(column, dict):
    raise EmitError("probe columns[0] must be an object")
  _keys(column, {"ordinal", "kind", "offset"}, "probe columns[0]")
  _exact(column["ordinal"], 0, "probe columns[0].ordinal")
  _exact(column["kind"], "String", "probe columns[0].kind")
  _exact(column["offset"], 0, "probe columns[0].offset")
  _validate_raw(document["raw"], positive_text, row_size)


def render_rust() -> str:
  # Keep this literal deliberately boring: it follows the existing generated
  # sheet style and contains no positive-row data or evidence-dependent text.
  return """use crate::error::PopulateError;
use crate::metadata::MetadataAdapter;
use ironworks::excel::Row;
use ironworks::sestring::SeString;
use std::result::Result;
impl MetadataAdapter for Addon {
  fn name() -> String {
    \"Addon\".to_string()
  }
  fn populate(row: &Row) -> Result<Self, PopulateError> {
    let offset = 0;
    Result::Ok(Addon::populate(row, offset)?)
  }
}
#[derive(Debug)]
pub struct AddonTextStruct {
  pub r#text: SeString
}
impl AddonTextStruct {
  pub fn populate(row: &Row, offset: usize) -> Result<Self, PopulateError> {
    Result::Ok(Self {
      r#text: row.field(0usize + offset)?.into_string()?
    })
  }
}
#[derive(Debug)]
pub struct Addon {
  pub r#text: AddonTextStruct
}
impl Addon {
  pub fn populate(row: &Row, offset: usize) -> Result<Self, PopulateError> {
    Result::Ok(Self {
      r#text: AddonTextStruct::populate(row, offset)?
    })
  }
}
"""


def descriptor(source_sha256: str, probe_sha256: str) -> dict[str, Any]:
  return {
    "format": DESCRIPTOR_FORMAT,
    "scope": SCOPE,
    "license": LICENSE,
    "source_sha256": source_sha256,
    "probe_sha256": probe_sha256,
    "sapphire_commit": SAPPHIRE_COMMIT,
    "archive_version": ARCHIVE_VERSION,
    "sheet": "Addon",
    "field_path": "Text.Text",
    "physical_column": {"ordinal": 0, "kind": "String", "offset": 0, "row_size": 4},
    "rust_source": "addon.rs",
    "verification_scope": "offline physical EXH/EXD probe and bounded source emission; not a generated accessor test",
    "bundle_claim": NOT_FULL_BUNDLE,
  }


def emit(sapphire_path: Path, probe_path: Path, output_dir: Path) -> None:
  sapphire, _ = load_json(sapphire_path)
  probe, probe_bytes = load_json(probe_path)
  source_sha256 = validate_sapphire(sapphire)
  validate_probe(probe)
  probe_sha256 = hashlib.sha256(probe_bytes).hexdigest()
  rust = render_rust()
  metadata = descriptor(source_sha256, probe_sha256)

  if output_dir.exists() or output_dir.is_symlink():
    raise EmitError(f"refusing to overwrite existing output directory: {output_dir}")
  try:
    output_dir.mkdir(parents=True, exist_ok=False)
  except OSError as error:
    raise EmitError(f"cannot create fresh output directory {output_dir}: {error}") from error
  try:
    (output_dir / "addon.rs").write_text(rust, encoding="utf-8", newline="\n")
    (output_dir / "addon_descriptor.json").write_text(
      json.dumps(metadata, indent=2, sort_keys=True) + "\n", encoding="utf-8", newline="\n"
    )
  except OSError as error:
    raise EmitError(f"cannot write generated output: {error}") from error


def main(argv: list[str] | None = None) -> int:
  parser = argparse.ArgumentParser(description=__doc__)
  parser.add_argument("--sapphire-json", required=True, type=Path)
  parser.add_argument("--probe-json", required=True, type=Path)
  parser.add_argument("--output-dir", required=True, type=Path)
  args = parser.parse_args(argv)
  try:
    emit(args.sapphire_json, args.probe_json, args.output_dir)
  except EmitError as error:
    print(f"error: {error}", file=sys.stderr)
    return 2
  return 0


if __name__ == "__main__":
  raise SystemExit(main())
