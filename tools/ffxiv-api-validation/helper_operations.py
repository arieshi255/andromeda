#!/usr/bin/env python3
"""Validate the narrow, separately-owned native helper proof manifest.

This manifest is intentionally not consumed by ``validate.py``.  It binds only
the source declarations that have an actual bounded Rust equivalent and keeps
the wider STD/container integration explicitly pending.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path
from typing import Any


PINNED_COMMIT = "cbc865fb8a24b434db4437daa565e024e4285f7b"
PINNED_IR_SHA256 = "f155531ec31eed5df5244ed9f607c857405d688276241ef6d07b2c4d8cebaf1f"
SHA256 = re.compile(r"^[0-9a-f]{64}$", re.IGNORECASE)


class Finding:
  def __init__(self, code: str, message: str) -> None:
    self.code = code
    self.message = message


def sha256(path: Path) -> str:
  digest = hashlib.sha256()
  with path.open("rb") as stream:
    for chunk in iter(lambda: stream.read(1024 * 1024), b""):
      digest.update(chunk)
  return digest.hexdigest()


def _masked_csharp(source: str) -> str:
  """Mask comments and literals while preserving indexes and newlines."""
  chars = list(source)
  state = "normal"
  raw_delimiter = 0
  index = 0
  while index < len(source):
    current = source[index]
    following = source[index + 1] if index + 1 < len(source) else ""
    if state == "normal":
      if current == "/" and following == "/":
        chars[index] = chars[index + 1] = " "
        index += 2
        state = "line-comment"
        continue
      if current == "/" and following == "*":
        chars[index] = chars[index + 1] = " "
        index += 2
        state = "block-comment"
        continue
      if current == '"':
        raw_delimiter = 0
        while index + raw_delimiter < len(source) and source[index + raw_delimiter] == '"':
          raw_delimiter += 1
        if raw_delimiter >= 3:
          state = "raw-string"
        else:
          state = "string"
        for position in range(index, index + raw_delimiter):
          chars[position] = " "
        index += raw_delimiter
        continue
      if current == "'":
        chars[index] = " "
        index += 1
        state = "char"
        continue
      index += 1
      continue
    if state == "line-comment":
      if current == "\n":
        state = "normal"
      elif current != "\r":
        chars[index] = " "
      index += 1
      continue
    if state == "block-comment":
      if current == "*" and following == "/":
        chars[index] = chars[index + 1] = " "
        index += 2
        state = "normal"
      else:
        if current not in "\r\n":
          chars[index] = " "
        index += 1
      continue
    if state == "raw-string":
      if source.startswith('"' * raw_delimiter, index):
        for position in range(index, index + raw_delimiter):
          chars[position] = " "
        index += raw_delimiter
        state = "normal"
      else:
        if current not in "\r\n":
          chars[index] = " "
        index += 1
      continue
    if state in {"string", "char"}:
      if current == "\\":
        chars[index] = " "
        if index + 1 < len(source) and source[index + 1] not in "\r\n":
          chars[index + 1] = " "
          index += 2
        else:
          index += 1
      elif state == "string" and current == '"':
        # C# verbatim strings use a doubled quote. The prefix is masked below
        # only as ordinary source text; either spelling must still hide braces.
        if following == '"':
          chars[index] = chars[index + 1] = " "
          index += 2
          continue
        chars[index] = " "
        index += 1
        state = "normal"
      elif state == "char" and current == "'":
        chars[index] = " "
        index += 1
        state = "normal"
      else:
        if current not in "\r\n":
          chars[index] = " "
        index += 1
  return "".join(chars)


def _matching(masked: str, opening: int, left: str = "{", right: str = "}") -> int | None:
  depth = 0
  for index in range(opening, len(masked)):
    if masked[index] == left:
      depth += 1
    elif masked[index] == right:
      depth -= 1
      if depth == 0:
        return index
  return None


def _normal(text: str) -> str:
  return re.sub(r"\s+", " ", text).strip()


def _type_body(source: str, masked: str, type_name: str) -> str | None:
  match = re.search(r"\b(?:class|interface|struct)\s+" + re.escape(type_name) + r"\b", masked)
  if match is None:
    return None
  opening = masked.find("{", match.end())
  closing = _matching(masked, opening) if opening >= 0 else None
  return source[opening:closing + 1] if closing is not None else None


def _method_candidates(source: str, masked: str, method: str) -> list[dict[str, Any]]:
  candidates: list[dict[str, Any]] = []
  for match in re.finditer(r"\b" + re.escape(method) + r"\s*\(", masked):
    opening_paren = masked.find("(", match.start(), match.end())
    closing_paren = _matching(masked, opening_paren, "(", ")")
    if closing_paren is None:
      continue
    cursor = closing_paren + 1
    while cursor < len(masked) and masked[cursor].isspace():
      cursor += 1
    if masked.startswith("=>", cursor):
      body_token = cursor
      body_end = source.find(";", cursor)
      if body_end < 0:
        continue
      body_end += 1
    elif cursor < len(masked) and masked[cursor] == "{":
      body_token = cursor
      body_end = _matching(masked, cursor)
      if body_end is None:
        continue
      body_end += 1
    else:
      continue
    line_start = source.rfind("\n", 0, match.start()) + 1
    declaration = source[line_start:body_token].strip()
    candidates.append({
      "start": match.start(),
      "bodyToken": body_token,
      "bodyEnd": body_end,
      "declaration": declaration,
      "maskedDeclaration": masked[line_start:body_token].strip(),
      "body": source[body_token:body_end],
      "expression": masked.startswith("=>", body_token)
    })
  return candidates


def _source_body(source: str, spec: dict[str, Any]) -> tuple[str, str] | None:
  masked = _masked_csharp(source)
  body_mode = spec.get("bodyMode", "method")
  if body_mode == "type":
    body = _type_body(source, masked, str(spec.get("typeName", "")))
    if body is None:
      return None
    signature = spec.get("signature")
    if signature is not None and _normal(str(signature)) not in _normal(masked):
      return None
    return body, ""
  candidates = _method_candidates(source, masked, str(spec.get("method", "")))
  occurrence = spec.get("occurrence", 0)
  if not isinstance(occurrence, int) or occurrence < 0 or occurrence >= len(candidates):
    return None
  candidate = candidates[occurrence]
  if "signature" in spec and _normal(candidate["maskedDeclaration"]) != _normal(str(spec["signature"])):
    return None
  selector = spec.get("bodySelector")
  if selector is not None:
    selected = _source_body(source, selector)
    return selected
  return candidate["body"], candidate["declaration"]


def _symbol_exists(source: str, symbol: str) -> bool:
  leaf = symbol.rsplit("::", 1)[-1]
  if re.search(r"\bfn\s+" + re.escape(leaf) + r"\b", source):
    return True
  if re.search(r"\b(?:struct|trait|enum|type)\s+" + re.escape(leaf) + r"\b", source):
    return True
  return False


def validate_manifest(
  manifest_path: Path,
  *,
  source_root: Path,
  artifact_root: Path,
  project_root: Path,
  verify_commit: bool = True
) -> tuple[list[Finding], dict[str, Any]]:
  findings: list[Finding] = []
  try:
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
  except (OSError, json.JSONDecodeError) as error:
    return [Finding("MANIFEST-READ", str(error))], {}
  if manifest.get("schemaVersion") != 1:
    findings.append(Finding("MANIFEST-SCHEMA", "expected helper proof schema 1"))
  if manifest.get("cloneCommit") != PINNED_COMMIT:
    findings.append(Finding("SOURCE-PIN", "manifest clone commit is not pinned"))
  if manifest.get("irSha256") != PINNED_IR_SHA256:
    findings.append(Finding("IR-HASH", "manifest is not bound to the approved final IR hash"))
  if verify_commit:
    try:
      actual_commit = subprocess.run(
        ["git", "-C", str(source_root), "rev-parse", "HEAD"],
        check=True, capture_output=True, text=True
      ).stdout.strip()
      if actual_commit != PINNED_COMMIT:
        findings.append(Finding("SOURCE-PIN", f"source clone is {actual_commit!r}, not pinned"))
    except (OSError, subprocess.CalledProcessError) as error:
      findings.append(Finding("SOURCE-PIN", f"cannot verify source clone commit: {error}"))

  mappings = manifest.get("mappings")
  if not isinstance(mappings, list) or not mappings:
    findings.append(Finding("MAPPINGS", "manifest has no bounded mappings"))
    mappings = []
  artifact_cache: dict[Path, str] = {}
  evidence_cache: dict[Path, str] = {}
  for mapping in mappings:
    identifier = str(mapping.get("id", "")) if isinstance(mapping, dict) else ""
    if not isinstance(mapping, dict) or not identifier:
      findings.append(Finding("MAPPING-IDENTITY", "mapping lacks an identity"))
      continue
    if mapping.get("status") != "bounded-equivalent" or mapping.get("nativeIntegration") != "pending":
      findings.append(Finding("MAPPING-SCOPE", f"{identifier} claims unsupported native completion"))
    source = mapping.get("source")
    rust = mapping.get("rust")
    if not isinstance(source, dict) or not isinstance(rust, dict):
      findings.append(Finding("MAPPING-PROOF", f"{identifier} lacks source or Rust proof"))
      continue
    source_path = source_root / str(source.get("path", ""))
    if not source_path.is_file():
      findings.append(Finding("SOURCE-MISSING", f"{identifier}: {source.get('path')}"))
    else:
      expected_source_hash = str(source.get("sha256", "")).lower()
      if not SHA256.fullmatch(expected_source_hash) or sha256(source_path) != expected_source_hash:
        findings.append(Finding("SOURCE-HASH", f"{identifier}: source hash mismatch"))
      try:
        source_text = source_path.read_text(encoding="utf-8")
        body = _source_body(source_text, source)
        if body is None:
          findings.append(Finding("SOURCE-IDENTITY", f"{identifier}: declaration/body selector is not verified"))
        else:
          actual_body, _ = body
          expected_body_hash = str(source.get("bodySha256", "")).lower()
          if not SHA256.fullmatch(expected_body_hash) or hashlib.sha256(actual_body.encode()).hexdigest() != expected_body_hash:
            findings.append(Finding("SOURCE-BODY-HASH", f"{identifier}: body hash mismatch"))
      except (OSError, UnicodeDecodeError) as error:
        findings.append(Finding("SOURCE-READ", f"{identifier}: {error}"))

    rust_path = artifact_root / str(rust.get("path", ""))
    if not rust_path.is_file():
      findings.append(Finding("RUST-MISSING", f"{identifier}: {rust.get('path')}"))
    else:
      expected_rust_hash = str(rust.get("sha256", "")).lower()
      if not SHA256.fullmatch(expected_rust_hash):
        findings.append(Finding("RUST-HASH", f"{identifier}: invalid Rust artifact hash"))
      else:
        actual = artifact_cache.setdefault(rust_path, sha256(rust_path))
        if actual != expected_rust_hash:
          findings.append(Finding("RUST-HASH", f"{identifier}: Rust artifact hash mismatch"))
      if not _symbol_exists(rust_path.read_text(encoding="utf-8"), str(rust.get("symbol", ""))):
        findings.append(Finding("RUST-SYMBOL", f"{identifier}: Rust symbol is absent"))

    evidence = mapping.get("evidence")
    if not isinstance(evidence, list) or not evidence:
      findings.append(Finding("EVIDENCE-MISSING", f"{identifier}: no successful evidence"))
    else:
      for item in evidence:
        if not isinstance(item, dict):
          findings.append(Finding("EVIDENCE-MISSING", f"{identifier}: malformed evidence"))
          continue
        evidence_path = project_root / str(item.get("path", ""))
        if not evidence_path.is_file():
          findings.append(Finding("EVIDENCE-MISSING", f"{identifier}: {item.get('path')}"))
          continue
        expected_evidence_hash = str(item.get("sha256", "")).lower()
        actual_evidence_hash = evidence_cache.setdefault(evidence_path, sha256(evidence_path))
        if not SHA256.fullmatch(expected_evidence_hash) or actual_evidence_hash != expected_evidence_hash:
          findings.append(Finding("EVIDENCE-HASH", f"{identifier}: evidence hash mismatch"))
        needles = item.get("contains", [])
        if isinstance(needles, str):
          needles = [needles]
        text = evidence_path.read_text(encoding="utf-8", errors="replace")
        for needle in needles if isinstance(needles, list) else []:
          if not isinstance(needle, str) or needle not in text:
            findings.append(Finding("EVIDENCE-CONTENT", f"{identifier}: successful result is absent"))
        success_marker = item.get("successContains", "test result: ok")
        if not isinstance(success_marker, str) or success_marker not in text:
          findings.append(Finding("EVIDENCE-CONTENT", f"{identifier}: evidence has no successful test result"))

  pending = manifest.get("pending", [])
  if not isinstance(pending, list):
    findings.append(Finding("PENDING", "pending surface must be an array"))
    pending = []
  for item in pending:
    if not isinstance(item, dict) or not item.get("symbol") or not item.get("reason"):
      findings.append(Finding("PENDING", "pending entry lacks symbol/reason"))
  summary = {
    "mappingCount": len(mappings),
    "pendingCount": len(pending),
    "artifactCount": len(artifact_cache),
    "evidenceCount": len(evidence_cache),
  }
  return findings, summary


def main(argv: list[str] | None = None) -> int:
  parser = argparse.ArgumentParser(description="Validate bounded native helper mappings")
  parser.add_argument("--manifest", type=Path, default=Path("scripts/ffxiv-api-coverage/helper-operations.json"))
  parser.add_argument("--source-root", type=Path, default=Path(".slim/clonedeps/repos/aers__FFXIVClientStructs"))
  parser.add_argument("--artifact-root", type=Path, default=Path("."))
  parser.add_argument("--project-root", type=Path, default=Path("."))
  parser.add_argument("--skip-commit", action="store_true")
  args = parser.parse_args(argv)
  findings, summary = validate_manifest(
    args.manifest,
    source_root=args.source_root,
    artifact_root=args.artifact_root,
    project_root=args.project_root,
    verify_commit=not args.skip_commit
  )
  print("helper-summary: " + json.dumps(summary, sort_keys=True, separators=(",", ":")))
  histogram: dict[str, int] = {}
  for finding in findings:
    histogram[finding.code] = histogram.get(finding.code, 0) + 1
  print("finding-histogram: " + ", ".join(f"{key}={value}" for key, value in sorted(histogram.items())) if histogram else "finding-histogram: none")
  for finding in findings[:20]:
    print(f"{finding.code}: {finding.message}", file=sys.stderr)
  print(f"helper-proof: {'FAIL' if findings else 'PASS'}")
  return 1 if findings else 0


if __name__ == "__main__":
  raise SystemExit(main())
