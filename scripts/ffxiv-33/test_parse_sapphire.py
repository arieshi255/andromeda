#!/usr/bin/env python3
"""Unit tests for the bounded Sapphire Addon parser."""

from __future__ import annotations

import hashlib
import json
from pathlib import Path
import shutil
import sys
import subprocess
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, str(Path(__file__).parent))
import parse_sapphire  # noqa: E402


def fixture(*declarations: str) -> str:
  # The reviewed declarations are intentionally positioned at Structs.h:139.
  return ("// preamble\n" * 138) + "\n".join(declarations) + "\n"


GOOD_HELPER = "struct AddonTextStruct { Excel::StringOffset Text; };"
GOOD_ADDON = "struct Addon { AddonTextStruct Text; };"


class ParseSapphireTests(unittest.TestCase):
  def test_positive_output_and_hash(self) -> None:
    source = fixture(GOOD_HELPER, GOOD_ADDON, "struct Other { int Value; };")
    with tempfile.TemporaryDirectory() as directory:
      source_path = Path(directory) / "Structs.h"
      output_path = Path(directory) / "candidate.json"
      source_path.write_text(source, encoding="utf-8")
      result = parse_sapphire.parse_text(source)
      result["source_sha256"] = hashlib.sha256(source.encode()).hexdigest()
      output_path.write_text(json.dumps(result, indent=2, sort_keys=True) + "\n", encoding="utf-8")
      result = json.loads(output_path.read_text(encoding="utf-8"))
      self.assertEqual(result["source_sha256"], hashlib.sha256(source.encode()).hexdigest())
      self.assertEqual(result["selected"]["Addon"]["field_path"], "Text.Text")
      self.assertEqual(result["selected"]["Addon"]["kind"], "string-offset")
      self.assertEqual(result["unselected_cpp_struct_declarations"], {"count": 1, "status": "NOT validated"})
      self.assertEqual(result["provenance"]["sapphire_commit"], parse_sapphire.EXPECTED_COMMIT)
      self.assertEqual(result["scope"], "Addon-only offline candidate")

  def assert_rejected(self, helper: str = GOOD_HELPER, addon: str = GOOD_ADDON) -> None:
    with self.assertRaises(parse_sapphire.ParseError):
      parse_sapphire.parse_text(fixture(helper, addon))

  def test_malformed_rejected(self) -> None:
    self.assert_rejected(helper="struct AddonTextStruct { Excel::StringOffset Text; ")

  def test_duplicate_rejected(self) -> None:
    with self.assertRaises(parse_sapphire.ParseError):
      parse_sapphire.parse_text(fixture(GOOD_HELPER, GOOD_ADDON, GOOD_ADDON))

  def test_array_rejected(self) -> None:
    self.assert_rejected(addon="struct Addon { AddonTextStruct Text[1]; };")

  def test_bitfield_rejected(self) -> None:
    self.assert_rejected(addon="struct Addon { AddonTextStruct Text : 1; };")

  def test_nested_declaration_rejected(self) -> None:
    self.assert_rejected(addon="struct Addon { struct Inner { int Value; }; AddonTextStruct Text; };")

  def test_selected_inheritance_clause_rejected(self) -> None:
    self.assert_rejected(addon="struct Addon : Base { AddonTextStruct Text; };")

  @unittest.skipUnless(shutil.which("git"), "git is required for provenance mutation test")
  def test_shape_preserving_mutation_fails_git_hash_verification(self) -> None:
    source = fixture(GOOD_HELPER, GOOD_ADDON)
    with tempfile.TemporaryDirectory() as directory:
      root = Path(directory)
      source_path = root / "deps" / "datReader" / "Exd" / "Structs.h"
      source_path.parent.mkdir(parents=True)
      source_path.write_text(source, encoding="utf-8")
      subprocess.run(["git", "init", "-q"], cwd=root, check=True)
      subprocess.run(["git", "add", "."], cwd=root, check=True)
      subprocess.run(
        [
          "git", "-c", "user.name=parser-test", "-c", "user.email=parser-test@example.invalid",
          "commit", "-q", "-m", "fixture",
        ],
        cwd=root,
        check=True,
      )
      commit = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=root, text=True).strip()
      with mock.patch.object(parse_sapphire, "EXPECTED_COMMIT", commit):
        self.assertEqual(parse_sapphire.parse_file(source_path)["provenance"]["status"], "verified")
        source_path.write_text(
          source.replace("AddonTextStruct Text; };", "AddonTextStruct Text; }; // mutation\n"), encoding="utf-8"
        )
        with self.assertRaisesRegex(parse_sapphire.ParseError, "source bytes do not match"):
          parse_sapphire.parse_file(source_path)

  def test_existing_output_is_not_overwritten(self) -> None:
    source = fixture(GOOD_HELPER, GOOD_ADDON)
    with tempfile.TemporaryDirectory() as directory:
      source_path = Path(directory) / "Structs.h"
      output_path = Path(directory) / "candidate.json"
      source_path.write_text(source, encoding="utf-8")
      output_path.write_text("keep", encoding="utf-8")
      self.assertEqual(parse_sapphire.main(["--source", str(source_path), "--output", str(output_path)]), 2)
      self.assertEqual(output_path.read_text(encoding="utf-8"), "keep")


if __name__ == "__main__":
  unittest.main()
