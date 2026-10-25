#!/usr/bin/env python3
"""Regression tests for the deliberately separate helper proof validator."""

from __future__ import annotations

import copy
import hashlib
import json
import tempfile
import unittest
from pathlib import Path

import helper_operations


ROOT = Path(__file__).resolve().parents[2]
MANIFEST = ROOT / "scripts/ffxiv-api-coverage/helper-operations.json"
SOURCE_ROOT = ROOT / ".slim/clonedeps/repos/aers__FFXIVClientStructs"


class HelperOperationsTests(unittest.TestCase):
  @classmethod
  def setUpClass(cls) -> None:
    cls.manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))

  def _one_mapping(self) -> dict:
    manifest = copy.deepcopy(self.manifest)
    manifest["mappings"] = [manifest["mappings"][0]]
    return manifest

  def _validate(self, manifest: dict, *, source_root: Path = SOURCE_ROOT, artifact_root: Path = ROOT,
                project_root: Path = ROOT) -> list[helper_operations.Finding]:
    with tempfile.TemporaryDirectory() as directory:
      manifest_path = Path(directory) / "helper-operations.json"
      manifest_path.write_text(json.dumps(manifest), encoding="utf-8")
      findings, _ = helper_operations.validate_manifest(
        manifest_path,
        source_root=source_root,
        artifact_root=artifact_root,
        project_root=project_root,
        verify_commit=False,
      )
      return findings

  def test_pinned_manifest_has_positive_bounded_proof(self) -> None:
    findings, summary = helper_operations.validate_manifest(
      MANIFEST,
      source_root=SOURCE_ROOT,
      artifact_root=ROOT,
      project_root=ROOT,
    )
    self.assertEqual([], findings)
    self.assertEqual({"mappingCount": 33, "pendingCount": 3, "artifactCount": 3, "evidenceCount": 1}, summary)

  def test_changed_source_fails_source_identity(self) -> None:
    manifest = self._one_mapping()
    with tempfile.TemporaryDirectory() as directory:
      source_root = Path(directory) / "clone"
      source_path = source_root / manifest["mappings"][0]["source"]["path"]
      source_path.parent.mkdir(parents=True)
      source_path.write_bytes((SOURCE_ROOT / manifest["mappings"][0]["source"]["path"]).read_bytes() + b"\n// mutation\n")
      findings = self._validate(manifest, source_root=source_root)
    self.assertIn("SOURCE-HASH", {finding.code for finding in findings})

  def test_changed_artifact_fails_artifact_hash(self) -> None:
    manifest = self._one_mapping()
    with tempfile.TemporaryDirectory() as directory:
      artifact_root = Path(directory) / "artifact"
      artifact_path = artifact_root / manifest["mappings"][0]["rust"]["path"]
      artifact_path.parent.mkdir(parents=True)
      artifact_path.write_bytes((ROOT / manifest["mappings"][0]["rust"]["path"]).read_bytes() + b"\n")
      findings = self._validate(manifest, artifact_root=artifact_root)
    self.assertIn("RUST-HASH", {finding.code for finding in findings})

  def test_changed_declared_hash_fails_even_when_files_are_unchanged(self) -> None:
    manifest = self._one_mapping()
    manifest["mappings"][0]["source"]["bodySha256"] = hashlib.sha256(b"not-the-source-body").hexdigest()
    findings = self._validate(manifest)
    self.assertIn("SOURCE-BODY-HASH", {finding.code for finding in findings})

  def test_missing_evidence_fails(self) -> None:
    manifest = self._one_mapping()
    manifest["mappings"][0]["evidence"] = []
    findings = self._validate(manifest)
    self.assertIn("EVIDENCE-MISSING", {finding.code for finding in findings})

  def test_evidence_without_successful_test_result_fails(self) -> None:
    manifest = self._one_mapping()
    manifest["mappings"][0]["evidence"][0]["successContains"] = "test result: failed"
    findings = self._validate(manifest)
    self.assertIn("EVIDENCE-CONTENT", {finding.code for finding in findings})

  def test_complete_native_wrapper_is_rejected_as_unverified(self) -> None:
    manifest = self._one_mapping()
    manifest["mappings"][0]["nativeIntegration"] = "complete"
    findings = self._validate(manifest)
    self.assertIn("MAPPING-SCOPE", {finding.code for finding in findings})

  def test_masked_source_parser_ignores_braces_in_literals_and_comments(self) -> None:
    source = 'class Fixture { /* } */ string text = "{ not code }"; string raw = @"{ still text }"; void M() { } }'
    masked = helper_operations._masked_csharp(source)
    opening = masked.index("{", masked.index("class"))
    self.assertEqual(source.rindex("}"), helper_operations._matching(masked, opening))


if __name__ == "__main__":
  unittest.main()
