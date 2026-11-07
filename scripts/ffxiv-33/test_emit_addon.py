#!/usr/bin/env python3
"""Focused tests for the bounded Addon emitter."""

from __future__ import annotations

import copy
import hashlib
import json
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).parent))
import emit_addon  # noqa: E402


SOURCE_HASH = "3a0d53001ee69e658857c29e1b98a5e17d86ccd4425e8aef04020efa5f91974f"


def sapphire() -> dict[str, object]:
  return {
    "format": "ffxiv-33-sapphire-addon-v1",
    "provenance": {
      "license": "AGPL-3.0",
      "note": "This metadata does not imply the full schema or game authorization.",
      "sapphire_commit": emit_addon.SAPPHIRE_COMMIT,
      "status": "verified",
    },
    "scope": "Addon-only offline candidate",
    "selected": {
      "Addon": {"field_path": "Text.Text", "kind": "string-offset"},
      "AddonTextStruct": {"field_path": "Text", "kind": "string-offset"},
    },
    "source_sha256": SOURCE_HASH,
    "unselected_cpp_struct_declarations": {"count": 455, "status": "NOT validated"},
  }


def probe() -> dict[str, object]:
  return {
    "format": "ffxiv-33-addon-exh-probe-v1",
    "archive_version": "2016.07.05.0000.0001",
    "row_size": 4,
    "row_kind": "Default",
    "columns": [{"ordinal": 0, "kind": "String", "offset": 0}],
    "positive_row_id": 1,
    "positive_english_addon": "OK",
    "exh_path": "exd/Addon.exh",
    "exd_path": "exd/Addon_0_en.exd",
    "raw_field_hex": "00000000",
    "raw_extraction_method": emit_addon.RAW_EXTRACTION_METHOD,
    "game_root": "/approved/ffxiv",
    "archive_repository": "ffxiv",
    "archive_category": "exd",
    "sheet": "Addon",
    "languages": [1, 2, 3, 4, 5, 7],
    "page_start_id": 0,
    "page_row_count": 102710,
    "rows_examined": 2,
    "verification_scope": "offline physical EXH/EXD probe; not a generated accessor test",
    "raw": {
      "row_definition_offset": 40,
      "row_data_offset": 60604,
      "structured_row_offset": 60610,
      "row_data_size": 10,
      "row_count": 1,
      "string_offset": 0,
      "string_data_offset": 60614,
      "string_bytes_hex": "4f4b00",
    },
  }


class EmitAddonTests(unittest.TestCase):
  def write_inputs(self, root: Path) -> tuple[Path, Path]:
    sapphire_path = root / "selected.json"
    probe_path = root / "probe.json"
    sapphire_path.write_text(json.dumps(sapphire(), indent=2, sort_keys=True) + "\n", encoding="utf-8")
    probe_path.write_text(json.dumps(probe(), indent=2, sort_keys=True) + "\n", encoding="utf-8")
    return sapphire_path, probe_path

  def test_accepted_fixture_emits_accessor_and_descriptor(self) -> None:
    with tempfile.TemporaryDirectory() as directory:
      root = Path(directory)
      sapphire_path, probe_path = self.write_inputs(root)
      output = root / "out"
      emit_addon.emit(sapphire_path, probe_path, output)
      rust = (output / "addon.rs").read_text(encoding="utf-8")
      descriptor = json.loads((output / "addon_descriptor.json").read_text(encoding="utf-8"))
      self.assertIn("pub struct AddonTextStruct", rust)
      self.assertIn("pub struct Addon", rust)
      self.assertIn("row.field(0usize + offset)?.into_string()?", rust)
      self.assertNotIn('"OK"', rust)
      self.assertEqual(descriptor["field_path"], "Text.Text")
      self.assertEqual(descriptor["physical_column"], {"ordinal": 0, "kind": "String", "offset": 0, "row_size": 4})
      self.assertEqual(descriptor["source_sha256"], SOURCE_HASH)
      self.assertEqual(
        descriptor["probe_sha256"], hashlib.sha256(probe_path.read_bytes()).hexdigest()
      )
      self.assertEqual(descriptor["license"], "AGPL-3.0")
      self.assertEqual(descriptor["bundle_claim"], emit_addon.NOT_FULL_BUNDLE)

  def test_deterministic_rendering_and_refuses_overwrite(self) -> None:
    with tempfile.TemporaryDirectory() as directory:
      root = Path(directory)
      sapphire_path, probe_path = self.write_inputs(root)
      first, second = root / "first", root / "second"
      emit_addon.emit(sapphire_path, probe_path, first)
      emit_addon.emit(sapphire_path, probe_path, second)
      self.assertEqual((first / "addon.rs").read_bytes(), (second / "addon.rs").read_bytes())
      self.assertEqual(
        (first / "addon_descriptor.json").read_bytes(), (second / "addon_descriptor.json").read_bytes()
      )
      with self.assertRaises(emit_addon.EmitError):
        emit_addon.emit(sapphire_path, probe_path, first)

  def test_physical_column_mutations_reject(self) -> None:
    for key, value in (("ordinal", 1), ("kind", "UInt32"), ("offset", 4)):
      with self.subTest(key=key):
        document = probe()
        document["columns"] = [dict(document["columns"][0])]  # type: ignore[index]
        document["columns"][0][key] = value  # type: ignore[index]
        with self.assertRaises(emit_addon.EmitError):
          emit_addon.validate_probe(document)

  def test_row_size_version_and_source_provenance_reject(self) -> None:
    for key, value in (("row_size", 8), ("row_kind", "Subrow"), ("archive_version", "wrong")):
      with self.subTest(key=key):
        document = probe()
        document[key] = value
        with self.assertRaises(emit_addon.EmitError):
          emit_addon.validate_probe(document)
    document = sapphire()
    document["source_sha256"] = "0" * 64
    with self.assertRaises(emit_addon.EmitError):
      emit_addon.validate_sapphire(document)

  def test_extra_keys_ambiguous_names_and_invalid_types_reject(self) -> None:
    document = probe()
    document["unexpected"] = True
    with self.assertRaises(emit_addon.EmitError):
      emit_addon.validate_probe(document)
    document = sapphire()
    document["selected"] = copy.deepcopy(document["selected"])
    document["selected"]["Alias"] = {"field_path": "Text.Text", "kind": "string-offset"}  # type: ignore[index]
    with self.assertRaises(emit_addon.EmitError):
      emit_addon.validate_sapphire(document)
    document = probe()
    document["positive_row_id"] = True
    with self.assertRaises(emit_addon.EmitError):
      emit_addon.validate_probe(document)

  def test_generator_field_mutation_breaks_positive_observable_contract(self) -> None:
    rendered = emit_addon.render_rust()
    expected = "row.field(0usize + offset)?.into_string()?"
    self.assertIn(expected, rendered)
    mutated = rendered.replace("row.field(0usize + offset)", "row.field(1usize + offset)")
    self.assertNotIn(expected, mutated)


if __name__ == "__main__":
  unittest.main()
