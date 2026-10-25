#!/usr/bin/env python3
import hashlib
import json
import struct
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import inspect_build as audit


def synthetic_pe(text: bytes, *, virtual_size: int | None = None, image_size: int | None = None, characteristics: int = 0x60000020) -> bytes:
  """Small PE32+ with a .text section whose RVA is not its raw file offset."""
  pe_offset = 0x80
  headers = bytearray(0x200)
  headers[:2] = b"MZ"
  struct.pack_into("<I", headers, 0x3C, pe_offset)
  nt = bytearray(24 + 0xF0 + 40)
  nt[:4] = b"PE\0\0"
  struct.pack_into("<HHIIIHH", nt, 4, 0x8664, 1, 0, 0, 0, 0xF0, 0x2022)
  optional = 24
  struct.pack_into("<H", nt, optional, 0x20B)
  struct.pack_into("<I", nt, optional + 16, 0x1000)
  struct.pack_into("<Q", nt, optional + 24, 0x140000000)
  struct.pack_into("<II", nt, optional + 32, 0x1000, 0x200)
  struct.pack_into("<II", nt, optional + 56, image_size or 0x3000, 0x200)
  section = optional + 0xF0
  nt[section:section + 8] = b".text\0\0\0"
  struct.pack_into("<IIII", nt, section + 8, virtual_size or len(text), 0x1000, len(text), 0x200)
  struct.pack_into("<I", nt, section + 36, characteristics)
  file_data = bytearray(headers)
  file_data[pe_offset:pe_offset + len(nt)] = nt
  file_data.extend(b"\0" * (0x200 - len(file_data)))
  file_data.extend(text)
  return bytes(file_data)


class InspectBuildTests(unittest.TestCase):
  def test_loader_mapping_uses_rva_and_zero_fill_not_raw_offset(self) -> None:
    image = audit.parse_pe(synthetic_pe(b"\x90\xE8\x01\0\0\0", virtual_size=0x20))
    self.assertEqual(image.read_rva(0x1000, 6), b"\x90\xE8\x01\0\0\0")
    self.assertEqual(image.read_rva(0x1006, 4), b"\0\0\0\0")
    self.assertNotEqual(image.sections[0].raw_offset, image.sections[0].rva)

  def test_negative_signed_follow_is_rejected(self) -> None:
    image = audit.parse_pe(synthetic_pe(b"\xE8\xFA\xEF\xFF\xFF"))
    target, error = audit.follow_relative(image, 0x1000, "explicit", (1,))
    self.assertEqual(target, 0x1000)
    self.assertIn("negative", error or "")

  def test_ambiguous_matches_are_not_first_match(self) -> None:
    image = audit.parse_pe(synthetic_pe(b"\x90\xAA\xBB\x90\xAA\xBB"))
    section = image.sections[0]
    pattern, mask = audit.parse_pattern("AA BB")
    self.assertEqual(audit.scan_pattern(image, section, pattern, mask), [0x1001, 0x1004])

  def test_section_bounds_are_enforced(self) -> None:
    image = audit.parse_pe(synthetic_pe(b"\x90", virtual_size=1))
    with self.assertRaises(audit.AuditError):
      image.read_rva(0x1001, 1)

  def test_invalid_pe_is_rejected(self) -> None:
    with self.assertRaises(audit.AuditError):
      audit.parse_pe(b"not a PE")

  def test_hash_drift_is_detectable(self) -> None:
    with tempfile.NamedTemporaryFile() as stream:
      stream.write(b"before")
      stream.flush()
      before = audit.sha256_file(Path(stream.name))
      stream.seek(0)
      stream.write(b"after!")
      stream.flush()
      self.assertNotEqual(before, audit.sha256_file(Path(stream.name)))

  def test_pattern_mask_is_strict(self) -> None:
    self.assertEqual(audit.parse_pattern("48 ?? af"), (b"H\0\xaf", b"\xff\0\xff"))
    with self.assertRaises(audit.AuditError):
      audit.parse_pattern("GG")

  def test_direct_target_in_non_executable_section_is_denied(self) -> None:
    image = audit.parse_pe(synthetic_pe(b"\x90", characteristics=0x40000040))
    self.assertIn("not executable", audit.target_permission_error(image, 0x1000, "member") or "")

  def test_static_target_in_non_readable_section_is_denied_and_valid_target_resolves(self) -> None:
    non_readable = audit.parse_pe(synthetic_pe(b"\x90", characteristics=0x20000020))
    self.assertIn("not readable", audit.target_permission_error(non_readable, 0x1000, "static-address") or "")
    readable = audit.parse_pe(synthetic_pe(b"\x90", characteristics=0x40000040))
    self.assertIsNone(audit.target_permission_error(readable, 0x1000, "static-address"))


if __name__ == "__main__":
  unittest.main()
