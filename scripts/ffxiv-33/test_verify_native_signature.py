#!/usr/bin/env python3
"""Unit tests for the offline PE/signature verifier.

Synthetic images exercise parser and rejection paths only.  They are never
treated as an installed-game positive; the reviewed hash prevents that.
"""

from __future__ import annotations

import hashlib
import os
from pathlib import Path
import struct
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).parent))
import verify_native_signature  # noqa: E402


PATTERN = verify_native_signature.PATTERN
LOWERCASER_EXACT = verify_native_signature.LOWERCASER_EXACT_PREFIX
TEXT_RAW = 0x400
TEXT_RVA = 0x1000
TEXT_SIZE = 0x30000


def synthetic_pe(
  *,
  text_characteristics: int = 0x60000020,
  text_payload: bytes = b"",
  data_payload: bytes = b"",
  machine: int = verify_native_signature.IMAGE_FILE_MACHINE_AMD64,
  optional_magic: int = verify_native_signature.IMAGE_NT_OPTIONAL_HDR64_MAGIC,
) -> bytes:
  """Build a small PE fixture; this helper does not model a game executable."""
  pe_offset = 0x80
  optional_size = 0xF0
  section_table = pe_offset + 4 + 20 + optional_size
  data_raw = TEXT_RAW + TEXT_SIZE
  data_size = max(0x200, len(data_payload))
  total = data_raw + data_size
  image = bytearray(total)
  image[:2] = b"MZ"
  struct.pack_into("<I", image, 0x3C, pe_offset)
  image[pe_offset:pe_offset + 4] = b"PE\0\0"
  file_header = pe_offset + 4
  struct.pack_into("<HHIIIHH", image, file_header, machine, 2, 0, 0, 0, optional_size, 0x2022)
  optional = file_header + 20
  struct.pack_into("<H", image, optional, optional_magic)
  struct.pack_into("<Q", image, optional + 24, verify_native_signature.EXPECTED_IMAGE_BASE)

  text_header = section_table
  image[text_header:text_header + 8] = b".text\0\0\0"
  struct.pack_into("<IIII", image, text_header + 8, TEXT_SIZE, TEXT_RVA, TEXT_SIZE, TEXT_RAW)
  struct.pack_into("<I", image, text_header + 36, text_characteristics)
  data_header = section_table + 40
  image[data_header:data_header + 8] = b".data\0\0\0"
  struct.pack_into("<IIII", image, data_header + 8, data_size, 0x31000, data_size, data_raw)
  struct.pack_into("<I", image, data_header + 36, 0xC0000040)
  image[TEXT_RAW:TEXT_RAW + len(text_payload)] = text_payload
  image[data_raw:data_raw + len(data_payload)] = data_payload
  return bytes(image)


def text_with_matches(*offsets: int, final_bytes: bytes = b"\x02\xc3") -> bytes:
  text = bytearray(TEXT_SIZE)
  for offset in offsets:
    relative = offset - TEXT_RAW
    text[relative:relative + len(verify_native_signature.WILDCARD_PREFIX)] = (
      verify_native_signature.WILDCARD_PREFIX
    )
    text[relative + len(verify_native_signature.WILDCARD_PREFIX):relative + 8] = final_bytes
  return synthetic_pe(text_payload=bytes(text))


def text_with_lowercaser_matches(*entries: tuple[int, bytes]) -> bytes:
  text = bytearray(TEXT_SIZE)
  for offset, tail in entries:
    if len(tail) != verify_native_signature.LOWERCASER_LENGTH - len(verify_native_signature.LOWERCASER_PREFIX):
      raise ValueError("lowercaser wildcard tail must be seven bytes")
    relative = offset - TEXT_RAW
    text[relative:relative + len(verify_native_signature.LOWERCASER_PREFIX)] = (
      verify_native_signature.LOWERCASER_PREFIX
    )
    tail_start = relative + len(verify_native_signature.LOWERCASER_PREFIX)
    text[tail_start:tail_start + len(tail)] = tail
  return synthetic_pe(text_payload=bytes(text))


class VerifyNativeSignatureTests(unittest.TestCase):
  def test_absent_pattern_rejected(self) -> None:
    image = synthetic_pe()
    with self.assertRaisesRegex(verify_native_signature.VerifyError, "absent"):
      verify_native_signature.scan_signature(image)

  def test_duplicate_pattern_rejected(self) -> None:
    text = bytearray(TEXT_SIZE)
    text[0x100:0x100 + len(PATTERN)] = PATTERN
    text[0x200:0x200 + len(PATTERN)] = PATTERN
    image = synthetic_pe(text_payload=bytes(text))
    with self.assertRaisesRegex(verify_native_signature.VerifyError, "ambiguous"):
      verify_native_signature.scan_signature(image)

  def test_duplicate_wildcard_match_rejected_even_when_final_bytes_differ(self) -> None:
    image = text_with_matches(
      verify_native_signature.EXPECTED_FILE_OFFSET,
      TEXT_RAW + 0x200,
      final_bytes=b"\x02\xc3",
    )
    mutated = bytearray(image)
    second = TEXT_RAW + 0x200
    mutated[second + 6:second + 8] = b"\x90\x90"
    with self.assertRaisesRegex(verify_native_signature.VerifyError, "ambiguous"):
      verify_native_signature.scan_signature(bytes(mutated))

  def test_exact_bytes_are_checked_after_unique_wildcard_match(self) -> None:
    image = text_with_matches(verify_native_signature.EXPECTED_FILE_OFFSET, final_bytes=b"\x90\x90")
    with self.assertRaisesRegex(verify_native_signature.VerifyError, "exact bytes differ"):
      verify_native_signature.scan_signature(image)

  def test_lowercaser_absent_rejected(self) -> None:
    with self.assertRaisesRegex(verify_native_signature.VerifyError, "lowercaser pattern absent"):
      verify_native_signature.scan_lowercaser(synthetic_pe())

  def test_lowercaser_duplicate_wildcard_tail_rejected(self) -> None:
    image = text_with_lowercaser_matches(
      (verify_native_signature.LOWERCASER_FILE_OFFSET, LOWERCASER_EXACT[9:]),
      (TEXT_RAW + 0x300, b"\x90\x91\x92\x93\x94\x95\x96"),
    )
    with self.assertRaisesRegex(verify_native_signature.VerifyError, "lowercaser pattern is ambiguous"):
      verify_native_signature.scan_lowercaser(image)

  def test_lowercaser_exact_prefix_rejected_after_unique_wildcard_match(self) -> None:
    image = text_with_lowercaser_matches(
      (verify_native_signature.LOWERCASER_FILE_OFFSET, b"\x90\x91\x92\x93\x94\x95\x96"),
    )
    with self.assertRaisesRegex(verify_native_signature.VerifyError, "lowercaser wildcard signature matched"):
      verify_native_signature.scan_lowercaser(image)

  def test_lowercaser_body_hash_rejected(self) -> None:
    image = text_with_lowercaser_matches(
      (verify_native_signature.LOWERCASER_FILE_OFFSET, LOWERCASER_EXACT[9:]),
    )
    with self.assertRaisesRegex(verify_native_signature.VerifyError, "lowercaser body SHA-256 mismatch"):
      verify_native_signature.scan_lowercaser(image)

  def test_lowercaser_non_executable_text_rejected(self) -> None:
    image = synthetic_pe(
      text_characteristics=0x40000040,
      text_payload=LOWERCASER_EXACT,
    )
    with self.assertRaisesRegex(verify_native_signature.VerifyError, "not executable"):
      verify_native_signature.scan_lowercaser(image)

  def test_non_executable_text_rejected(self) -> None:
    image = synthetic_pe(text_characteristics=0x40000040, text_payload=PATTERN)
    with self.assertRaisesRegex(verify_native_signature.VerifyError, "not executable"):
      verify_native_signature.scan_signature(image)

  def test_pattern_in_data_is_not_a_text_match(self) -> None:
    image = synthetic_pe(data_payload=PATTERN)
    with self.assertRaisesRegex(verify_native_signature.VerifyError, "absent"):
      verify_native_signature.scan_signature(image)

  def test_truncated_and_unsupported_images_rejected(self) -> None:
    with self.assertRaisesRegex(verify_native_signature.VerifyError, "truncated"):
      verify_native_signature.parse_pe(b"MZ" + b"\0" * 10)
    image = synthetic_pe(machine=0x14C)
    with self.assertRaisesRegex(verify_native_signature.VerifyError, "unsupported architecture"):
      verify_native_signature.parse_pe(image)
    image = synthetic_pe(optional_magic=0x10B)
    with self.assertRaisesRegex(verify_native_signature.VerifyError, "unsupported architecture"):
      verify_native_signature.parse_pe(image)

  def test_wrong_hash_rejects_before_synthetic_image_can_be_positive(self) -> None:
    image = synthetic_pe()
    self.assertNotEqual(hashlib.sha256(image).hexdigest(), verify_native_signature.EXPECTED_SHA256)
    with self.assertRaisesRegex(verify_native_signature.VerifyError, "SHA-256 mismatch"):
      verify_native_signature.verify_bytes(image)

  def test_wrong_section_and_duplicate_text_rejected(self) -> None:
    image = bytearray(synthetic_pe())
    pe_offset = struct.unpack_from("<I", image, 0x3C)[0]
    section_table = pe_offset + 4 + 20 + struct.unpack_from("<H", image, pe_offset + 4 + 16)[0]
    image[section_table + 40:section_table + 48] = b".text\0\0\0"
    with self.assertRaisesRegex(verify_native_signature.VerifyError, "exactly one .text"):
      verify_native_signature.scan_signature(bytes(image))

  def test_cli_failure_does_not_create_or_modify_files(self) -> None:
    image = synthetic_pe()
    with tempfile.TemporaryDirectory() as directory:
      exe = Path(directory) / "candidate.exe"
      exe.write_bytes(image)
      before = exe.read_bytes()
      self.assertEqual(verify_native_signature.main(["--exe", str(exe)]), 2)
      self.assertEqual(exe.read_bytes(), before)

  def test_genuine_executable_positive_when_parent_supplies_it(self) -> None:
    supplied = os.environ.get("FFXIV_33_EXE")
    if not supplied:
      self.skipTest("parent validation supplies FFXIV_33_EXE for the genuine read-only executable")
    result = verify_native_signature.verify_file(Path(supplied))
    self.assertEqual(result["sha256"], verify_native_signature.EXPECTED_SHA256)
    self.assertEqual(result["match"]["file_offset"], "0x1c0d0")  # type: ignore[index]
    self.assertEqual(result["lowercaser"]["file_offset"], "0x1d180")  # type: ignore[index]
    self.assertEqual(result["lowercaser"]["rva"], "0x1dd80")  # type: ignore[index]
    self.assertEqual(result["lowercaser"]["body_length"], 228)  # type: ignore[index]
    self.assertEqual(  # type: ignore[index]
      result["lowercaser"]["body_sha256"], verify_native_signature.LOWERCASER_BODY_SHA256
    )
    self.assertEqual(  # type: ignore[index]
      result["lowercaser"]["bytes"], verify_native_signature.LOWERCASER_EXACT_PREFIX.hex(" ")
    )


if __name__ == "__main__":
  unittest.main()
