#!/usr/bin/env python3
"""Offline, full-catalog FFXIV route audit.

This tool intentionally reads the executable as a PE file; it does not load,
start, attach to, or otherwise execute it.  The route catalog is authoritative
for signatures and signed-rel32 follow metadata.  Virtual routes are retained
in the report but cannot be checked without a receiver instance.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import struct
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import Any, Iterable


PINNED_SOURCE_COMMIT = "cbc865fb8a24b434db4437daa565e024e4285f7b"
PINNED_SOURCE_VERSION = "2026.10.16.0000.0000"
PINNED_IR_SHA256 = "f155531ec31eed5df5244ed9f607c857405d688276241ef6d07b2c4d8cebaf1f"
EXPECTED_EXE_NAME = "ffxiv_dx11.exe"
EXPECTED_SHA256 = "46a52ab1dbe80b9a8d6c4d4531bf66693904200c5135facacd053ef28a5de14a"
EXPECTED_MACHINE = 0x8664
EXPECTED_COUNTS = {"member": 1808, "virtual": 906, "static-address": 117}
IMAGE_SCN_MEM_EXECUTE = 0x20000000
IMAGE_SCN_MEM_READ = 0x40000000
MAX_MAPPED_REGION = 512 * 1024 * 1024


class AuditError(ValueError):
  """A malformed or unsafe audit input."""


@dataclass(frozen=True)
class Section:
  name: str
  rva: int
  virtual_size: int
  raw_offset: int
  raw_size: int
  characteristics: int

  @property
  def mapped_size(self) -> int:
    return max(self.virtual_size, self.raw_size)

  @property
  def end_rva(self) -> int:
    return self.rva + self.mapped_size


@dataclass(frozen=True)
class PEImage:
  data: bytes
  machine: int
  image_base: int
  image_size: int
  size_headers: int
  section_alignment: int
  entry_rva: int
  sections: tuple[Section, ...]

  def section_for_rva(self, rva: int) -> Section | None:
    if 0 <= rva < self.size_headers:
      return None
    for section in self.sections:
      if section.rva <= rva < section.end_rva:
        return section
    return None

  def contains_rva(self, rva: int, size: int = 1) -> bool:
    if size < 0 or rva < 0:
      return False
    if rva < self.size_headers and rva + size <= self.size_headers:
      return rva + size <= len(self.data)
    section = self.section_for_rva(rva)
    return section is not None and rva + size <= section.end_rva and rva + size <= self.image_size

  def read_rva(self, rva: int, size: int) -> bytes:
    """Read loader-mapped bytes, including section zero-fill."""
    if size < 0 or size > MAX_MAPPED_REGION or not self.contains_rva(rva, size):
      raise AuditError(f"RVA read outside mapped image: 0x{rva:x}+{size}")
    if rva < self.size_headers:
      return self.data[rva:rva + size]
    section = self.section_for_rva(rva)
    assert section is not None
    result = bytearray()
    cursor = rva
    remaining = size
    while remaining:
      offset = cursor - section.rva
      chunk = min(remaining, section.mapped_size - offset)
      raw_chunk = max(0, min(chunk, section.raw_size - offset))
      if raw_chunk:
        file_offset = section.raw_offset + offset
        if file_offset + raw_chunk > len(self.data):
          raise AuditError(f"section raw data outside file: {section.name}")
        result.extend(self.data[file_offset:file_offset + raw_chunk])
      result.extend(b"\0" * (chunk - raw_chunk))
      cursor += chunk
      remaining -= chunk
      if remaining:
        # A valid PE has non-overlapping sections.  Refuse to silently cross a
        # gap or section boundary while doing a loader-shaped read.
        next_section = self.section_for_rva(cursor)
        if next_section is None or next_section != section:
          raise AuditError(f"RVA read crosses section boundary: 0x{rva:x}+{size}")
    return bytes(result)

  def mapped_section_bytes(self, section: Section) -> bytes:
    return self.read_rva(section.rva, section.mapped_size)


def _u16(data: bytes, offset: int) -> int:
  return struct.unpack_from("<H", data, offset)[0]


def _u32(data: bytes, offset: int) -> int:
  return struct.unpack_from("<I", data, offset)[0]


def _u64(data: bytes, offset: int) -> int:
  return struct.unpack_from("<Q", data, offset)[0]


def parse_pe(data: bytes) -> PEImage:
  if len(data) < 0x40 or data[:2] != b"MZ":
    raise AuditError("invalid PE: missing DOS header")
  pe_offset = _u32(data, 0x3c)
  if pe_offset < 0x40 or pe_offset + 24 > len(data) or data[pe_offset:pe_offset + 4] != b"PE\0\0":
    raise AuditError("invalid PE: missing NT headers")
  coff = pe_offset + 4
  machine = _u16(data, coff)
  section_count = _u16(data, coff + 2)
  optional_size = _u16(data, coff + 16)
  optional = coff + 20
  if optional + optional_size > len(data) or optional_size < 112:
    raise AuditError("invalid PE: truncated optional header")
  magic = _u16(data, optional)
  if magic != 0x20B:
    raise AuditError(f"unsupported PE optional-header magic: 0x{magic:x}")
  image_base = _u64(data, optional + 24)
  section_alignment = _u32(data, optional + 32)
  size_headers = _u32(data, optional + 60)
  image_size = _u32(data, optional + 56)
  entry_rva = _u32(data, optional + 16)
  if not section_alignment or not image_size or size_headers > len(data):
    raise AuditError("invalid PE: impossible image bounds")
  section_table = optional + optional_size
  if section_table + section_count * 40 > len(data):
    raise AuditError("invalid PE: truncated section table")
  sections: list[Section] = []
  for index in range(section_count):
    offset = section_table + index * 40
    raw_name = data[offset:offset + 8].split(b"\0", 1)[0]
    try:
      name = raw_name.decode("ascii")
    except UnicodeDecodeError as error:
      raise AuditError("invalid PE: non-ASCII section name") from error
    virtual_size = _u32(data, offset + 8)
    rva = _u32(data, offset + 12)
    raw_size = _u32(data, offset + 16)
    raw_offset = _u32(data, offset + 20)
    characteristics = _u32(data, offset + 36)
    if raw_size and (raw_offset > len(data) or raw_offset + raw_size > len(data)):
      raise AuditError(f"invalid PE: raw section outside file: {name}")
    if not virtual_size and not raw_size:
      continue
    section = Section(name, rva, virtual_size, raw_offset, raw_size, characteristics)
    if section.end_rva > image_size:
      raise AuditError(f"invalid PE: section outside SizeOfImage: {name}")
    if section.mapped_size > MAX_MAPPED_REGION:
      raise AuditError(f"invalid PE: section mapping is unreasonably large: {name}")
    if any(section.rva < old.end_rva and old.rva < section.end_rva for old in sections):
      raise AuditError(f"invalid PE: overlapping sections: {name}")
    sections.append(section)
  return PEImage(data, machine, image_base, image_size, size_headers, section_alignment, entry_rva, tuple(sections))


def sha256_bytes(data: bytes) -> str:
  return hashlib.sha256(data).hexdigest()


def sha256_file(path: Path) -> str:
  digest = hashlib.sha256()
  with path.open("rb") as stream:
    for chunk in iter(lambda: stream.read(1024 * 1024), b""):
      digest.update(chunk)
  return digest.hexdigest()


def _compact(value: object) -> bytes:
  return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode("utf-8")


def parse_pattern(value: Any) -> tuple[bytes, bytes]:
  if not isinstance(value, str) or not value.strip():
    raise AuditError("bindingAddress must be a non-empty masked byte string")
  tokens = value.split()
  bytes_: list[int] = []
  mask: list[int] = []
  for token in tokens:
    if token == "??":
      bytes_.append(0)
      mask.append(0)
    elif len(token) == 2 and all(char in "0123456789abcdefABCDEF" for char in token):
      bytes_.append(int(token, 16))
      mask.append(0xFF)
    else:
      raise AuditError(f"invalid signature mask token: {token!r}")
  if not any(mask):
    raise AuditError("signature must contain a fixed byte")
  return bytes(bytes_), bytes(mask)


def _follow_offsets(route: dict[str, Any]) -> tuple[str, tuple[int, ...]]:
  explicit = route.get("relativeFollow")
  auto = route.get("autoRelativeFollow")
  if not isinstance(auto, bool):
    raise AuditError("autoRelativeFollow must be boolean")
  if auto and explicit is not None:
    raise AuditError("route cannot request both auto and explicit relative follow")
  if auto:
    return "auto", ()
  if explicit is None:
    return "none", ()
  values = explicit if isinstance(explicit, list) else str(explicit).split(",")
  try:
    offsets = tuple(int(item) for item in values)
  except (TypeError, ValueError) as error:
    raise AuditError(f"invalid relativeFollow: {explicit!r}") from error
  if not offsets or any(offset < 0 or offset > 0xFFFF for offset in offsets):
    raise AuditError(f"invalid relativeFollow offsets: {explicit!r}")
  return "explicit", offsets


def _pattern_anchor(pattern: bytes, mask: bytes) -> tuple[int, bytes]:
  best_start = best_end = 0
  start = None
  for index, fixed in enumerate(mask + b"\0"):
    if fixed and start is None:
      start = index
    elif not fixed and start is not None:
      if index - start > best_end - best_start:
        best_start, best_end = start, index
      start = None
  return best_start, pattern[best_start:best_end]


def _pattern_matches(blob: bytes, offset: int, pattern: bytes, mask: bytes) -> bool:
  if offset < 0 or offset + len(pattern) > len(blob):
    return False
  return all(not wanted or pattern[index] == blob[offset + index] for index, wanted in enumerate(mask))


def scan_pattern(image: PEImage, section: Section, pattern: bytes, mask: bytes, blob: bytes | None = None) -> list[int]:
  if blob is None:
    blob = image.mapped_section_bytes(section)
  anchor_offset, anchor = _pattern_anchor(pattern, mask)
  result: list[int] = []
  cursor = 0
  while True:
    found = blob.find(anchor, cursor)
    if found < 0:
      return result
    candidate = found - anchor_offset
    if _pattern_matches(blob, candidate, pattern, mask):
      result.append(section.rva + candidate)
    cursor = found + 1


def follow_relative(image: PEImage, start_rva: int, mode: str, offsets: Iterable[int]) -> tuple[int, str | None]:
  current = start_rva
  hops = (1,) if mode == "auto" else tuple(offsets)
  if mode == "auto":
    try:
      opcode = image.read_rva(current, 1)[0]
    except AuditError as error:
      return current, str(error)
    if opcode not in (0xE8, 0xE9):
      return current, None
  for offset in hops:
    try:
      displacement = struct.unpack("<i", image.read_rva(current + offset, 4))[0]
    except (AuditError, struct.error) as error:
      return current, str(error)
    target = current + offset + 4 + displacement
    if target < 0:
      return current, "negative signed-rel32 target"
    current = target
  if not image.contains_rva(current, 1):
    return current, "resolved target outside mapped image"
  return current, None


def target_permission_error(image: PEImage, target_rva: int, binding_kind: str) -> str | None:
  """Apply the runtime route-domain permission rule without reading memory.

  Direct/member targets must be executable code. Static-address targets are
  read-only route targets and must be in a readable section. This is a PE
  section-rights check, not proof that a call or dereference is safe.
  """
  section = image.section_for_rva(target_rva)
  if section is None:
    return "resolved target has no PE section permissions"
  if binding_kind == "member":
    required = IMAGE_SCN_MEM_EXECUTE
    label = "executable"
  elif binding_kind == "static-address":
    required = IMAGE_SCN_MEM_READ
    label = "readable"
  else:
    return f"permission check does not support binding kind: {binding_kind}"
  if not section.characteristics & required:
    return f"resolved target section {section.name} is not {label}"
  return None


def _route_counts(entries: list[dict[str, Any]]) -> dict[str, int]:
  counts: dict[str, int] = {}
  for entry in entries:
    kind = entry.get("bindingKind")
    counts[kind] = counts.get(kind, 0) + 1
  return counts


def _identity_file(path: Path, data: bytes, image: PEImage, version: str) -> dict[str, Any]:
  return {
    "path": str(path),
    "fileSize": len(data),
    "sha256": sha256_bytes(data),
    "version": version,
    "machine": f"0x{image.machine:x}",
    "imageBase": f"0x{image.image_base:x}",
    "imageSize": image.image_size,
    "entryRva": f"0x{image.entry_rva:x}",
    "sections": [
      {
        "name": section.name,
        "rva": f"0x{section.rva:x}",
        "virtualSize": section.virtual_size,
        "rawOffset": section.raw_offset,
        "rawSize": section.raw_size,
        "mappedSize": section.mapped_size,
        "characteristics": f"0x{section.characteristics:x}",
      }
      for section in image.sections
    ],
  }


def audit_routes(image: PEImage, routes: dict[str, Any]) -> tuple[list[dict[str, Any]], dict[str, Any]]:
  entries = routes.get("entries")
  if not isinstance(entries, list):
    raise AuditError("route catalog has no entries array")
  if routes.get("schemaVersion") != 1 or routes.get("irSha256") != PINNED_IR_SHA256:
    raise AuditError("route catalog schema or pinned IR hash mismatch")
  counts = _route_counts(entries)
  if len(entries) != 2831 or counts != EXPECTED_COUNTS:
    raise AuditError(f"unexpected canonical route counts: {counts}")
  text = next((section for section in image.sections if section.name == ".text"), None)
  if text is None:
    raise AuditError("PE has no .text section")
  text_blob = image.mapped_section_bytes(text)
  results: list[dict[str, Any]] = []
  stats: dict[str, dict[str, int]] = {}
  for entry in entries:
    kind = entry.get("bindingKind")
    stat = stats.setdefault(kind, {"total": 0, "resolved": 0, "notFound": 0, "ambiguous": 0, "invalid": 0, "invalidTargetRights": 0, "receiverRequired": 0})
    stat["total"] += 1
    route = entry.get("route")
    if not isinstance(route, dict):
      raise AuditError(f"missing route for {entry.get('logicalId')}")
    row = {"logicalId": entry.get("logicalId"), "marker": entry.get("marker"), "bindingKind": kind}
    if kind == "virtual":
      if route.get("vtableSlot") is None:
        raise AuditError(f"virtual route has no vtable slot: {entry.get('logicalId')}")
      row.update({"status": "receiver-required", "offlineVerified": False, "reason": "virtual slot requires a live receiver; no heap dereference or execution"})
      stat["receiverRequired"] += 1
      results.append(row)
      continue
    if kind not in ("member", "static-address"):
      raise AuditError(f"unknown binding kind: {kind!r}")
    try:
      pattern, mask = parse_pattern(route.get("bindingAddress"))
      mode, offsets = _follow_offsets(route)
    except AuditError as error:
      row.update({"status": "invalid-route", "offlineVerified": False, "error": str(error)})
      stat["invalid"] += 1
      results.append(row)
      continue
    candidates = scan_pattern(image, text, pattern, mask, text_blob)
    row.update({
      "scanRegion": {"name": text.name, "rva": f"0x{text.rva:x}", "mappedSize": text.mapped_size},
      "patternLength": len(pattern),
      "fixedByteCount": sum(mask),
      "relativeFollow": mode if mode != "explicit" else list(offsets),
      "matchStartRvas": [f"0x{candidate:x}" for candidate in candidates],
    })
    if not candidates:
      row.update({"status": "not-found", "offlineVerified": False})
      stat["notFound"] += 1
      results.append(row)
      continue
    if len(candidates) != 1:
      row.update({"status": "ambiguous", "offlineVerified": False})
      stat["ambiguous"] += 1
      results.append(row)
      continue
    target, error = follow_relative(image, candidates[0], mode, offsets)
    row["targetRva"] = f"0x{target:x}"
    if error:
      row.update({"status": "invalid-follow", "offlineVerified": False, "error": error})
      stat["invalid"] += 1
    else:
      target_section = image.section_for_rva(target)
      row["targetSection"] = target_section.name if target_section is not None else "headers"
      rights_error = target_permission_error(image, target, kind)
      if rights_error:
        row.update({"status": "invalid-target-rights", "offlineVerified": False, "error": rights_error})
        stat["invalid"] += 1
        stat["invalidTargetRights"] += 1
      else:
        row.update({"status": "resolved", "offlineVerified": True})
        stat["resolved"] += 1
    results.append(row)
  return results, {"bindingKinds": stats, "scanPolicy": "expected .text only; no whole-image fallback"}


def _load_parent_identity(path: Path | None) -> dict[str, Any] | None:
  if path is None or not path.exists():
    return None
  try:
    value = json.loads(path.read_text(encoding="utf-8"))
  except (OSError, json.JSONDecodeError) as error:
    raise AuditError(f"invalid parent identity file: {path}") from error
  if not isinstance(value, dict):
    raise AuditError("parent identity must be an object")
  return value


def audit_build(exe: Path, version_file: Path, route_path: Path, output: Path, identity_path: Path | None = None) -> dict[str, Any]:
  before = sha256_file(exe)
  data = exe.read_bytes()
  if sha256_bytes(data) != before:
    raise AuditError("executable changed while reading")
  if before != EXPECTED_SHA256:
    raise AuditError(f"candidate executable hash mismatch: {before}")
  image = parse_pe(data)
  version = version_file.read_text(encoding="utf-8").strip()
  if version != PINNED_SOURCE_VERSION:
    raise AuditError(f"version mismatch: {version!r}")
  if exe.name.casefold() != EXPECTED_EXE_NAME:
    raise AuditError(f"unexpected executable basename: {exe.name}")
  if image.machine != EXPECTED_MACHINE:
    raise AuditError(f"unexpected machine: 0x{image.machine:x}")
  parent = _load_parent_identity(identity_path)
  if parent is not None:
    mismatches = {
      key: (parent.get(key), expected)
      for key, expected in (("sha256", before), ("version", version), ("file_size", len(data)))
      if key in parent and parent.get(key) != expected
    }
    # Existing identity.json uses file_size; tolerate the JSON spelling only
    # as an input convention, never as an RVA or route source.
    if mismatches:
      raise AuditError(f"parent identity mismatch: {mismatches}")
  routes = json.loads(route_path.read_text(encoding="utf-8"))
  results, summary = audit_routes(image, routes)
  after = sha256_file(exe)
  if after != before:
    raise AuditError("executable changed during audit")
  counts = _route_counts(routes["entries"])
  identity = _identity_file(exe, data, image, version)
  source_facts = {
    "sourceCommit": PINNED_SOURCE_COMMIT,
    "sourceVersion": PINNED_SOURCE_VERSION,
    "irSha256": routes["irSha256"],
    "routingSha256": sha256_file(route_path),
    "callableCount": len(routes["entries"]),
    "counts": counts,
    "identity": identity,
  }
  source_facts_digest = sha256_bytes(_compact(source_facts))
  tool_hash = sha256_file(Path(__file__))
  exceptions = [
    row["logicalId"]
    for row in results
    if row["status"] in {"not-found", "ambiguous", "invalid-route", "invalid-follow", "invalid-target-rights"}
  ]
  direct_results = [row for row in results if row["bindingKind"] != "virtual"]
  direct_ready = not any(row["status"] != "resolved" for row in direct_results)
  report = {
    "schemaVersion": 1,
    "audit": {"tool": "tools/ffxiv-api-validation/inspect_build.py", "auditToolSha256": tool_hash, "offline": True},
    "auditToolSha256": tool_hash,
    "source": {"commit": PINNED_SOURCE_COMMIT, "version": PINNED_SOURCE_VERSION, "irSha256": routes["irSha256"], "canonicalRouteCount": len(routes["entries"]), "counts": counts},
    "signatureScanCount": len(direct_results),
    "virtualReceiverRequiredCount": sum(1 for row in results if row["bindingKind"] == "virtual"),
    "identity": identity,
    "candidateSha256": before,
    "candidateVersion": version,
    "sectionRVAs": {section.name: f"0x{section.rva:x}" for section in image.sections},
    "parentIdentity": str(identity_path) if identity_path else None,
    "gameFileSha256Before": before,
    "gameFileSha256After": after,
    "gameFileUnchanged": before == after,
    "sourceFactsDigest": source_facts_digest,
    "readiness": {
      "directAndStaticSignaturesResolved": direct_ready,
      "virtualSlotsOfflineVerified": False,
      "runtimeAdmission": "deny-unresolved-or-ambiguous",
      "exceptionCount": len(exceptions),
      "exceptionIds": exceptions,
    },
    "summary": summary,
    "bindings": results,
    "limitations": [
      "Virtual slots are retained in the full 2,831-entry catalog but are not offline-verified because they require a receiver; no heap dereference or execution was performed.",
      "Signature resolution is not independent ABI or layout proof; the pinned FFXIVClientStructs source/compiled metadata remains authoritative.",
      "Static read spans, including the canonical 96-byte MacroDecoder and Tm36 records, are metadata/read-span distinctions and are not runtime pointer dereferences.",
      "Unresolved, ambiguous, malformed, or out-of-bounds routes must deny any existing runtime admission gate.",
    ],
    "canonicalMetadataNotes": {
      "staticReadPointee96": ["FFXIVClientStructs.FFXIV.Component.Text.MacroDecoder.GetMacroTime (MacroDecoder)", "FFXIVClientStructs.STD.Tm (Tm36)"],
      "interpretation": "Existing canonical metadata/read-span distinction; not a new ABI or layout claim and not a clock-only profile gate.",
    },
  }
  output.parent.mkdir(parents=True, exist_ok=True)
  output.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
  return report


def main(argv: list[str] | None = None) -> int:
  parser = argparse.ArgumentParser(description=__doc__)
  parser.add_argument("--exe", type=Path, required=True)
  parser.add_argument("--version-file", type=Path, required=True)
  parser.add_argument("--routes", type=Path, required=True)
  parser.add_argument("--output", type=Path, required=True)
  parser.add_argument("--identity-file", type=Path)
  args = parser.parse_args(argv)
  identity_file = args.identity_file
  if identity_file is None:
    candidate_identity = args.output.parent / "identity.json"
    if candidate_identity.exists():
      identity_file = candidate_identity
  try:
    report = audit_build(args.exe, args.version_file, args.routes, args.output, identity_file)
  except (OSError, AuditError, json.JSONDecodeError) as error:
    print(f"inspect_build: ERROR: {error}", file=sys.stderr)
    return 2
  statuses: dict[str, int] = {}
  for row in report["bindings"]:
    statuses[row["status"]] = statuses.get(row["status"], 0) + 1
  print(json.dumps({"output": str(args.output), "statuses": statuses, "gameFileUnchanged": report["gameFileUnchanged"]}, sort_keys=True))
  return 0 if report["gameFileUnchanged"] else 2


if __name__ == "__main__":
  raise SystemExit(main())
