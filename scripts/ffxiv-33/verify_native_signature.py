#!/usr/bin/env python3
"""Verify two opaque FFXIV 3.3 native research candidates.

This is an offline, read-only PE byte check.  It does not load or execute the
image and it does not admit a runtime binding.  The accepted hash is the hash
of the one supplied 3.3 executable; synthetic images are useful only for
testing rejection and PE parsing behavior.
"""

from __future__ import annotations

import argparse
from dataclasses import dataclass
import hashlib
import json
from pathlib import Path
import struct
import sys


EXPECTED_SHA256 = "d818584c782bbe3cacbc2b306391e6f3246bc3065c517a3324784e49d572ba12"
EXPECTED_IMAGE_BASE = 0x140000000
EXPECTED_FILE_OFFSET = 0x1C0D0
EXPECTED_RVA = 0x1CCD0
WILDCARD_PREFIX = bytes.fromhex("48 8B 01 0F B6 04")
PATTERN = WILDCARD_PREFIX + bytes.fromhex("02 C3")
WILDCARD_LENGTH = 8
WILDCARD_PATTERN = "48 8B 01 0F B6 04 ?? ??"

LOWERCASER_FILE_OFFSET = 0x1D180
LOWERCASER_RVA = 0x1DD80
LOWERCASER_PREFIX = bytes.fromhex("45 33 C0 4C 8B C9 4C 39 41")
LOWERCASER_PATTERN = "45 33 C0 4C 8B C9 4C 39 41 ?? ?? ?? ?? ?? ?? ??"
LOWERCASER_VALUES = bytes.fromhex("45 33 C0 4C 8B C9 4C 39 41") + b"\0" * 7
LOWERCASER_MASK = b"\xff" * 9 + b"\0" * 7
LOWERCASER_EXACT_PREFIX = bytes.fromhex("45 33 C0 4C 8B C9 4C 39 41 10 0F 86 D0 00 00 00")
LOWERCASER_LENGTH = 16
LOWERCASER_BODY_LENGTH = 228
LOWERCASER_BODY_SHA256 = "85a20a0d1eaee7769464042d1ea8da5bead323063bdfe9e0038ad95b78d6b799"
SCOPE = "opaque GetCharAt and provisional lowercaser research candidates; no runtime admission"

IMAGE_FILE_MACHINE_AMD64 = 0x8664
IMAGE_NT_OPTIONAL_HDR64_MAGIC = 0x20B
IMAGE_SCN_MEM_EXECUTE = 0x20000000
SECTION_HEADER_SIZE = 40


class VerifyError(RuntimeError):
  """The supplied image is not the reviewed PE or does not meet its contract."""


@dataclass(frozen=True)
class Section:
  name: str
  virtual_size: int
  virtual_address: int
  raw_size: int
  raw_offset: int
  characteristics: int

  @property
  def executable(self) -> bool:
    return bool(self.characteristics & IMAGE_SCN_MEM_EXECUTE)

  def contains_file_range(self, offset: int, size: int = 1) -> bool:
    return self.raw_size > 0 and self.raw_offset <= offset and offset + size <= self.raw_offset + self.raw_size


@dataclass(frozen=True)
class PEImage:
  machine: int
  optional_magic: int
  image_base: int
  sections: tuple[Section, ...]


@dataclass(frozen=True)
class SignatureSpec:
  name: str
  anchor: bytes
  values: bytes
  masks: bytes
  length: int
  expected_file_offset: int
  expected_rva: int
  exact_prefix: bytes
  body_length: int = 0
  body_sha256: str | None = None

  def matches_at(self, data: bytes, offset: int) -> bool:
    if offset + self.length > len(data):
      return False
    return all(
      (actual & mask) == (value & mask)
      for actual, value, mask in zip(data[offset:offset + self.length], self.values, self.masks)
    )


ACCESSOR_SPEC = SignatureSpec(
  name="GetCharAt accessor",
  anchor=WILDCARD_PREFIX,
  values=PATTERN,
  masks=b"\xff" * 6 + b"\0" * 2,
  length=WILDCARD_LENGTH,
  expected_file_offset=EXPECTED_FILE_OFFSET,
  expected_rva=EXPECTED_RVA,
  exact_prefix=PATTERN,
)
LOWERCASER_SPEC = SignatureSpec(
  name="lowercaser",
  anchor=LOWERCASER_PREFIX,
  values=LOWERCASER_VALUES,
  masks=LOWERCASER_MASK,
  length=LOWERCASER_LENGTH,
  expected_file_offset=LOWERCASER_FILE_OFFSET,
  expected_rva=LOWERCASER_RVA,
  exact_prefix=LOWERCASER_EXACT_PREFIX,
  body_length=LOWERCASER_BODY_LENGTH,
  body_sha256=LOWERCASER_BODY_SHA256,
)


def _require(data: bytes, offset: int, size: int, detail: str) -> None:
  if offset < 0 or size < 0 or offset > len(data) or size > len(data) - offset:
    raise VerifyError(f"truncated PE: {detail}")


def _u16(data: bytes, offset: int, detail: str) -> int:
  _require(data, offset, 2, detail)
  return struct.unpack_from("<H", data, offset)[0]


def _u32(data: bytes, offset: int, detail: str) -> int:
  _require(data, offset, 4, detail)
  return struct.unpack_from("<I", data, offset)[0]


def _u64(data: bytes, offset: int, detail: str) -> int:
  _require(data, offset, 8, detail)
  return struct.unpack_from("<Q", data, offset)[0]


def parse_pe(data: bytes) -> PEImage:
  """Parse only the PE fields needed by this verifier, failing closed."""
  _require(data, 0, 0x40, "DOS header")
  if data[:2] != b"MZ":
    raise VerifyError("not a PE image: missing DOS MZ signature")
  pe_offset = _u32(data, 0x3C, "DOS e_lfanew")
  _require(data, pe_offset, 4 + 20, "NT headers")
  if data[pe_offset:pe_offset + 4] != b"PE\0\0":
    raise VerifyError("not a PE image: missing NT signature")

  file_header = pe_offset + 4
  machine = _u16(data, file_header, "COFF machine")
  if machine != IMAGE_FILE_MACHINE_AMD64:
    raise VerifyError(f"unsupported architecture: COFF machine 0x{machine:04x}")
  section_count = _u16(data, file_header + 2, "COFF section count")
  optional_size = _u16(data, file_header + 16, "COFF optional-header size")
  optional = file_header + 20
  _require(data, optional, optional_size, "optional header")
  optional_magic = _u16(data, optional, "optional-header magic")
  if optional_magic != IMAGE_NT_OPTIONAL_HDR64_MAGIC:
    raise VerifyError(f"unsupported architecture: optional-header magic 0x{optional_magic:04x}")
  if optional_size < 32:
    raise VerifyError("truncated PE: PE32+ optional header has no complete image base")
  image_base = _u64(data, optional + 24, "PE32+ image base")
  if image_base != EXPECTED_IMAGE_BASE:
    raise VerifyError(
      f"unexpected preferred image base: 0x{image_base:x}, expected 0x{EXPECTED_IMAGE_BASE:x}"
    )

  section_table = optional + optional_size
  table_size = section_count * SECTION_HEADER_SIZE
  _require(data, section_table, table_size, "section table")
  sections: list[Section] = []
  for index in range(section_count):
    offset = section_table + index * SECTION_HEADER_SIZE
    raw_name = data[offset:offset + 8].split(b"\0", 1)[0]
    try:
      name = raw_name.decode("ascii")
    except UnicodeDecodeError as error:
      raise VerifyError(f"invalid section name at index {index}") from error
    virtual_size, virtual_address, raw_size, raw_offset = struct.unpack_from("<IIII", data, offset + 8)
    characteristics = _u32(data, offset + 36, f"section {name or index} characteristics")
    if raw_size:
      _require(data, raw_offset, raw_size, f"section {name or index} raw bytes")
    sections.append(Section(name, virtual_size, virtual_address, raw_size, raw_offset, characteristics))

  # Overlapping raw sections make a file-offset-to-section claim ambiguous.
  nonempty = [section for section in sections if section.raw_size]
  for index, left in enumerate(nonempty):
    left_end = left.raw_offset + left.raw_size
    for right in nonempty[index + 1:]:
      right_end = right.raw_offset + right.raw_size
      if left.raw_offset < right_end and right.raw_offset < left_end:
        raise VerifyError(f"ambiguous PE: overlapping raw sections {left.name!r} and {right.name!r}")

  return PEImage(machine, optional_magic, image_base, tuple(sections))


def _text_section(image: PEImage) -> Section:
  matches = [section for section in image.sections if section.name == ".text"]
  if len(matches) != 1:
    raise VerifyError(f"expected exactly one .text section, found {len(matches)}")
  section = matches[0]
  if not section.executable:
    raise VerifyError(".text section is not executable")
  if not section.raw_size:
    raise VerifyError(".text section has no raw bytes")
  return section


def _wildcard_matches(data: bytes, section: Section, spec: SignatureSpec) -> list[int]:
  """Find one masked signature at every effective candidate in executable .text."""
  start = section.raw_offset
  end = start + section.raw_size
  matches: list[int] = []
  cursor = start
  while True:
    found = data.find(spec.anchor, cursor, end)
    if found < 0:
      return matches
    if found + spec.length <= end and spec.matches_at(data, found):
      matches.append(found)
    cursor = found + 1


def _scan_spec(data: bytes, image: PEImage, spec: SignatureSpec) -> tuple[Section, int, int]:
  section = _text_section(image)
  matches = _wildcard_matches(data, section, spec)
  if not matches:
    raise VerifyError(f"{spec.name} pattern absent from executable .text")
  if len(matches) != 1:
    offsets = ", ".join(f"0x{offset:x}" for offset in matches)
    raise VerifyError(
      f"{spec.name} pattern is ambiguous in executable .text: {len(matches)} matches ({offsets})"
    )
  file_offset = matches[0]
  rva = section.virtual_address + (file_offset - section.raw_offset)
  if file_offset != spec.expected_file_offset or rva != spec.expected_rva:
    raise VerifyError(
      f"{spec.name} pattern found at unexpected location: "
      f"file offset 0x{file_offset:x}, RVA 0x{rva:x}"
    )
  if not section.contains_file_range(file_offset, spec.length):
    raise VerifyError(f"{spec.name} pattern is outside the executable .text raw range")
  if data[file_offset:file_offset + len(spec.exact_prefix)] != spec.exact_prefix:
    actual = data[file_offset:file_offset + spec.length].hex(" ")
    raise VerifyError(
      f"{spec.name} wildcard signature matched at the expected location, but exact bytes differ: "
      f"got {actual}, expected {spec.exact_prefix.hex(' ')}"
    )
  if spec.body_length:
    if not section.contains_file_range(file_offset, spec.body_length):
      raise VerifyError(f"{spec.name} body is outside the executable .text raw range")
    body = data[file_offset:file_offset + spec.body_length]
    body_digest = hashlib.sha256(body).hexdigest()
    if body_digest != spec.body_sha256:
      raise VerifyError(
        f"{spec.name} body SHA-256 mismatch: got {body_digest}, expected {spec.body_sha256}"
      )
  return section, file_offset, rva


def scan_signature(data: bytes, image: PEImage | None = None) -> tuple[Section, int, int]:
  """Find the accessor pattern in executable .text and return section, offset, RVA."""
  image = parse_pe(data) if image is None else image
  return _scan_spec(data, image, ACCESSOR_SPEC)


def scan_lowercaser(data: bytes, image: PEImage | None = None) -> tuple[Section, int, int]:
  """Find and validate the lowercaser wildcard, exact prefix, and body hash."""
  image = parse_pe(data) if image is None else image
  return _scan_spec(data, image, LOWERCASER_SPEC)


def verify_bytes(data: bytes) -> dict[str, object]:
  """Verify one image and return deterministic evidence JSON data."""
  digest = hashlib.sha256(data).hexdigest()
  if digest != EXPECTED_SHA256:
    raise VerifyError(f"SHA-256 mismatch: got {digest}, expected {EXPECTED_SHA256}")
  image = parse_pe(data)
  section, file_offset, rva = scan_signature(data, image)
  lower_section, lower_file_offset, lower_rva = scan_lowercaser(data, image)
  lower_body_sha256 = hashlib.sha256(
    data[lower_file_offset:lower_file_offset + LOWERCASER_BODY_LENGTH]
  ).hexdigest()
  lower_exact_bytes = data[lower_file_offset:lower_file_offset + LOWERCASER_LENGTH].hex(" ")
  return {
    "format": "ffxiv-33-native-signature-v1",
    "scope": SCOPE,
    "sha256": digest,
    "pe": {
      "architecture": "AMD64",
      "format": "PE32+",
      "preferred_image_base": f"0x{image.image_base:x}",
    },
    "match": {
      "bytes": PATTERN.hex(" "),
      "file_offset": f"0x{file_offset:x}",
      "matched_bytes": PATTERN.hex(" "),
      "pattern": WILDCARD_PATTERN,
      "rva": f"0x{rva:x}",
      "section": section.name,
      "va": f"0x{image.image_base + rva:x}",
    },
    "lowercaser": {
      "body_length": LOWERCASER_BODY_LENGTH,
      "body_sha256": lower_body_sha256,
      "bytes": lower_exact_bytes,
      "file_offset": f"0x{lower_file_offset:x}",
      "matched_bytes": lower_exact_bytes,
      "mask": LOWERCASER_MASK.hex(" "),
      "pattern": LOWERCASER_PATTERN,
      "rva": f"0x{lower_rva:x}",
      "section": lower_section.name,
      "va": f"0x{image.image_base + lower_rva:x}",
      "values": LOWERCASER_VALUES.hex(" "),
    },
  }


def verify_file(path: Path) -> dict[str, object]:
  try:
    data = path.read_bytes()
  except OSError as error:
    raise VerifyError(f"cannot read executable {path}: {error}") from error
  return verify_bytes(data)


def main(argv: list[str] | None = None) -> int:
  parser = argparse.ArgumentParser(description=__doc__)
  parser.add_argument("--exe", required=True, type=Path, help="explicit read-only path to the 3.3 executable")
  args = parser.parse_args(argv)
  try:
    result = verify_file(args.exe)
  except VerifyError as error:
    print(f"error: {error}", file=sys.stderr)
    return 2
  print(json.dumps(result, indent=2, sort_keys=True))
  return 0


if __name__ == "__main__":
  raise SystemExit(main())
