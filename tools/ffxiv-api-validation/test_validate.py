#!/usr/bin/env python3
import json
import hashlib
import io
import tempfile
import unittest
from unittest import mock
from pathlib import Path

import validate


def complete_ir() -> dict:
    return {
        "schemaVersion": 2,
        "cloneCommit": validate.PINNED_COMMIT,
        "sources": [{"path": "Api.cs", "sha256": "a" * 64, "origin": "api", "disposition": "compiled-api-input"}],
        "types": [{
            "id": "T:Fixture.Widget", "signature": "global::Fixture.Widget", "origin": "source",
            "sourcePath": "Api.cs", "layoutEvidence": "unmanaged-layout-oracle",
        }],
        "members": [{
            "id": "F:Fixture.Widget.Value", "containingTypeId": "T:Fixture.Widget", "signature": "global::Fixture.Widget.Value",
            "name": "Value", "origin": "source", "sourcePath": "Api.cs", "translation": "declaration",
        }],
        "unsupported": [],
    }


def complete_coverage(ir: dict) -> dict:
    def row(item: dict) -> dict:
        return {
            "symbolId": item["id"], "status": "verified", "verified": True,
            "scope": "native-required", "artifactPath": "src/widget.rs",
            "artifactSha256": "b" * 64, "rustPath": "fixture::Widget", "evidence": ["fixture-test"],
        }
    return {
        "schemaVersion": 2, "cloneCommit": validate.PINNED_COMMIT, "irSha256": "a" * 64,
        "sources": ir["sources"], "types": [row(item) for item in ir["types"]],
        "members": [row(item) for item in ir["members"]],
    }


def generic_ir() -> dict:
    definition = {
        "id": "T:Fixture.Leaf`1", "signature": "global::Fixture.Leaf<T>", "origin": "source",
        "sourcePath": "Api.cs", "genericArity": 1,
    }
    instance_id = "T:generic-instance:" + "1" * 64
    member_definition = {
        "id": "F:Fixture.Leaf`1.Value", "containingTypeId": definition["id"], "signature": "Value",
        "name": "Value", "kind": "Field", "origin": "source", "sourcePath": "Api.cs", "type": "T",
    }
    instance = {
        "id": instance_id, "signature": "global::Fixture.Leaf<int>", "origin": "generic-instance",
        "isGenericInstance": True, "genericDefinitionId": definition["id"], "genericArguments": ["int"],
        "sourcePath": "Api.cs", "effectiveSize": 4, "effectiveStride": 4, "alignment": 4,
        "layoutEvidence": "unmanaged-layout-oracle",
    }
    member = {
        "id": "M:generic-instance:" + "2" * 64, "containingTypeId": instance_id,
        "genericDefinitionMemberId": member_definition["id"], "signature": "Value", "name": "Value",
        "kind": "Field", "origin": "generic-instance", "sourcePath": "Api.cs", "type": "int",
        "fieldOffset": 0, "fieldOffsetVerified": True,
    }
    return {
        "schemaVersion": 2, "cloneCommit": validate.PINNED_COMMIT,
        "sources": [{"path": "Api.cs", "sha256": "a" * 64, "origin": "api", "disposition": "compiled-api-input"}],
        "types": [definition, instance], "members": [member_definition, member], "unsupported": [],
        "closedGenericLayouts": [{"typeId": instance_id, "genericDefinitionId": definition["id"], "genericArguments": ["int"], "size": 4, "stride": 4, "alignment": 4, "fieldTypes": {"Value": "int"}, "evidence": "unmanaged-layout-oracle"}],
    }


def proof_fixture(root: Path) -> tuple[dict, dict, str]:
    ir = complete_ir()
    ir["types"][0].update({"classification": "native-source", "effectiveSize": 4, "layoutEvidence": "unmanaged-layout-oracle"})
    ir["members"][0]["classification"] = "native-source"
    artifact = root / "src" / "widget.rs"
    artifact.parent.mkdir()
    artifact.write_text("pub struct Widget;\n", encoding="utf-8")
    artifact_hash = hashlib.sha256(artifact.read_bytes()).hexdigest()
    coverage = complete_coverage(ir)
    ir_hash = hashlib.sha256(json.dumps(ir).encode()).hexdigest()
    coverage["irSha256"] = ir_hash
    coverage["sourceRequired"] = {"types": 1, "members": 1, "rejectedTypes": 0, "rejectedMembers": 0}
    coverage["provenance"] = {
        "irSha256": ir_hash,
        "cloneCommit": validate.PINNED_COMMIT,
        "sourceHashes": ir["sources"],
        "frameworkRegistry": "finite:",
    }
    for row in coverage["types"] + coverage["members"]:
        row["artifactPath"] = "src/widget.rs"
        row["artifactSha256"] = artifact_hash
    return ir, coverage, ir_hash


def write_fixture(root: Path, ir: dict, coverage: dict) -> tuple[Path, Path]:
    ir_path = root / "ir.v2.json"
    coverage_path = root / "coverage.json"
    ir_path.write_text(json.dumps(ir), encoding="utf-8")
    coverage_path.write_text(json.dumps(coverage), encoding="utf-8")
    return ir_path, coverage_path


class ValidationTests(unittest.TestCase):
    def test_streaming_current_capture_accepts_provenance_shape(self) -> None:
        ir = {
            "schemaVersion": 2,
            "cloneCommit": validate.PINNED_COMMIT,
            "sources": [{"path": "Api.cs", "sha256": "a" * 64, "origin": "api", "disposition": "compiled-api-input"}],
            "types": [{
                "id": "T:Fixture.Widget", "signature": "global::Fixture.Widget", "origin": "source",
                "sourcePath": "Api.cs", "classification": "native-source", "effectiveSize": 4,
                "layoutEvidence": "unmanaged-layout-oracle",
            }],
            "members": [{
                "id": "F:Fixture.Widget.Value", "containingTypeId": "T:Fixture.Widget",
                "signature": "global::Fixture.Widget.Value", "name": "Value", "origin": "source",
                "sourcePath": "Api.cs", "classification": "native-source",
            }],
            "unsupported": [],
            "closedGenericLayouts": [],
        }
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            ir_path = root / "ir.v2.json"
            ir_path.write_text(json.dumps(ir), encoding="utf-8")
            artifact = root / "src" / "widget.rs"
            artifact.parent.mkdir()
            artifact.write_text("pub struct Widget;\n", encoding="utf-8")
            artifact_hash = hashlib.sha256(artifact.read_bytes()).hexdigest()
            coverage = {
                "schemaVersion": 2,
                "types": [{
                    "id": "T:Fixture.Widget", "sourcePath": "Api.cs", "classification": "native-source",
                    "status": "emitted", "verified": True, "artifactPath": "src/widget.rs",
                    "artifactSha256": artifact_hash, "rustPath": "fixture::Widget", "evidence": ["fixture-test"],
                }, {
                    "id": "T:framework:global::System.Guid", "sourcePath": "framework://global::System.Guid",
                    "classification": "runtime-support", "status": "emitted",
                }],
                "members": [{
                    "id": "F:Fixture.Widget.Value", "sourcePath": "Api.cs",
                    "classification": "native-source", "status": "emitted", "verified": True,
                    "artifactPath": "src/widget.rs", "artifactSha256": artifact_hash,
                    "rustPath": "fixture::Widget::Value", "evidence": ["fixture-test"],
                }],
                "sourceRequired": {"types": 1, "members": 1, "rejectedTypes": 0, "rejectedMembers": 0},
                "provenance": {
                    "irPath": "ir.v2.json",
                    "irSha256": hashlib.sha256(ir_path.read_bytes()).hexdigest(),
                    "cloneCommit": validate.PINNED_COMMIT,
                    "sourceHashes": [{"path": "Api.cs", "sha256": "a" * 64}],
                    "frameworkRegistry": "finite:System.Guid",
                },
            }
            coverage_path = root / "coverage.json"
            coverage_path.write_text(json.dumps(coverage), encoding="utf-8")
            findings, summary = validate._current_capture_validation(ir_path, coverage_path, None, None, root)
            with mock.patch("sys.stdout", new_callable=io.StringIO), mock.patch("sys.stderr", new_callable=io.StringIO):
                self.assertEqual(validate.run("delivery", ir_path, coverage_path, None, None, root, None, root), 0)
                self.assertEqual(validate.run("delivery", ir_path, coverage_path, None, None, root, None, root, True), 0)
        self.assertEqual(findings.total, 0)
        self.assertEqual(summary["sourceTypeGaps"], 0)
        self.assertEqual(summary["sourceMemberGaps"], 0)

    def test_small_and_forced_streaming_paths_reject_unproven_native_mutations(self) -> None:
        def assert_both_fail(mutate) -> None:
            with tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                ir, coverage, ir_hash = proof_fixture(root)
                mutate(ir, coverage, root)
                ir_path, coverage_path = write_fixture(root, ir, coverage)
                small = validate.check_coverage(ir, coverage, ir_sha256=ir_hash, artifact_root=root)
                streamed, _ = validate._current_capture_validation(ir_path, coverage_path, None, None, root)
                self.assertTrue(small, mutate.__name__)
                self.assertGreater(streamed.total, 0, mutate.__name__)

        mutations = [
            lambda ir, coverage, root: [row.update({"status": "emitted", "verified": False}) for row in coverage["types"] + coverage["members"]],
            lambda ir, coverage, root: [row.pop("artifactPath") for row in coverage["types"] + coverage["members"]],
            lambda ir, coverage, root: [row.pop("artifactSha256") for row in coverage["types"] + coverage["members"]],
            lambda ir, coverage, root: [row.update({"artifactSha256": "0" * 64}) for row in coverage["types"] + coverage["members"]],
            lambda ir, coverage, root: root.joinpath("src/widget.rs").write_text("changed\n", encoding="utf-8"),
            lambda ir, coverage, root: [row.pop("evidence") for row in coverage["types"] + coverage["members"]],
            lambda ir, coverage, root: [row.update({"evidence": []}) for row in coverage["types"] + coverage["members"]],
            lambda ir, coverage, root: ir["types"][0].update({"classification": "compiler-infrastructure"}),
            lambda ir, coverage, root: coverage["types"][0].update({"classification": "compiler-infrastructure"}),
        ]
        for mutation in mutations:
            assert_both_fail(mutation)

    def test_small_and_forced_streaming_paths_reject_forged_canonical_redirect(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            ir, coverage, ir_hash = proof_fixture(root)
            ir["types"].append({"id": "T:Fixture.Alias", "signature": "global::Fixture.Alias", "origin": "generated", "classification": "compiler-infrastructure"})
            alias = dict(coverage["types"][0])
            alias.update({"symbolId": "T:Fixture.Alias", "scope": "clr-equivalent", "status": "mapped", "reason": "reviewed"})
            coverage["types"].append(alias)
            scope_map = {"schemaVersion": 1, "mappings": [{
                "symbolId": "T:Fixture.Alias", "scope": "clr-equivalent", "canonicalId": "T:Fixture.Missing",
                "capabilityStatus": "reviewed-nonlayout-redirect", "reason": "forged",
                "layoutEvidence": {"legacyExtent": "0x4", "canonicalExtent": "0x4", "layoutEquivalent": True, "addedCanonicalFields": []},
                "evidence": ["review"],
            }]}
            ir_path, coverage_path = write_fixture(root, ir, coverage)
            small = validate.check_coverage(ir, coverage, ir_sha256=ir_hash, artifact_root=root, scope_map=scope_map)
            streamed, _ = validate._current_capture_validation(ir_path, coverage_path, None, scope_map, root)
        self.assertTrue(any(item.code == "SCOPE-CANONICAL-DELIVERY" for item in small))
        self.assertGreater(streamed.histogram.get("SCOPE-CANONICAL-DELIVERY", 0), 0)

    def test_verified_legacy_descriptor_resolves_pending_scope_in_both_paths(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            ir, coverage, ir_hash = proof_fixture(root)
            scope_map = {"schemaVersion": 1, "mappings": [{
                "symbolId": "T:Fixture.Widget", "scope": "native-required",
                "capabilityStatus": "required-legacy-descriptor", "status": "pending",
                "evidence": ["review"],
            }]}
            ir_path, coverage_path = write_fixture(root, ir, coverage)
            small = validate.check_coverage(ir, coverage, ir_sha256=ir_hash, artifact_root=root, scope_map=scope_map)
            streamed, _ = validate._current_capture_validation(ir_path, coverage_path, None, scope_map, root)
        self.assertFalse(any(item.code == "SCOPE-PENDING" for item in small))
        self.assertEqual(streamed.histogram.get("SCOPE-PENDING", 0), 0)

    def test_verified_shared_artifact_manifest_works_in_both_paths(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            ir, coverage, ir_hash = proof_fixture(root)
            entries = [{
                "symbolId": row["symbolId"], "artifactPath": row.pop("artifactPath"),
                "artifactSha256": row.pop("artifactSha256"), "verified": True,
                "irSha256": ir_hash,
            } for row in coverage["types"] + coverage["members"]]
            coverage = {"artifactManifest": entries, **coverage}
            ir_path, coverage_path = write_fixture(root, ir, coverage)
            small = validate.check_coverage(ir, coverage, ir_sha256=ir_hash, artifact_root=root)
            streamed, _ = validate._current_capture_validation(ir_path, coverage_path, None, None, root)
        self.assertEqual(small, [])
        self.assertEqual(streamed.total, 0)

    def test_complete_synthetic_fixture_passes_inventory_and_delivery(self) -> None:
        ir = complete_ir()
        self.assertEqual(validate.check_ir(ir, None), [])
        self.assertEqual(validate.check_coverage(ir, complete_coverage(ir)), [])

    def test_missing_member_fails_full_delivery(self) -> None:
        ir = complete_ir()
        coverage = complete_coverage(ir)
        coverage["members"] = []
        findings = validate.check_coverage(ir, coverage)
        self.assertTrue(any(item.code == "DELIVERY-GAP" for item in findings))

    def test_unresolved_is_not_complete(self) -> None:
        ir = complete_ir()
        coverage = complete_coverage(ir)
        coverage["types"][0]["status"] = "unsupported"
        coverage["types"][0]["verified"] = False
        self.assertTrue(any(item.code == "DELIVERY-UNRESOLVED" for item in validate.check_coverage(ir, coverage)))

    def test_generated_origin_does_not_invent_clr_infrastructure_scope(self) -> None:
        ir = complete_ir()
        coverage = complete_coverage(ir)
        coverage["types"][0].update({"classification": "generated-infrastructure"})
        coverage["types"][0].pop("scope")
        self.assertTrue(any(item.code == "SCOPE-CLASSIFICATION" for item in validate.check_coverage(ir, coverage)))

    def test_generated_inherited_behavior_cannot_be_excluded_as_clr(self) -> None:
        ir = complete_ir()
        ir["members"][0]["id"] = "M:Fixture.Widget.Inheritance.Getter"
        ir["members"][0]["sourcePath"] = "Widget.Inheritance.InteropGenerator.g.cs"
        coverage = complete_coverage(ir)
        coverage["members"][0].update({"scope": "clr-infrastructure", "status": "excluded", "reason": "compiler generated", "evidence": ["review"]})
        scope_map = {"schemaVersion": 1, "mappings": [{"symbolId": coverage["members"][0]["symbolId"], "scope": "clr-infrastructure", "reason": "compiler generated", "evidence": ["review"]}]}
        self.assertTrue(any(item.code == "SCOPE-NATIVE-REQUIRED" for item in validate.check_coverage(ir, coverage, scope_map=scope_map)))

    def test_reviewed_clr_alias_requires_canonical_mapping_evidence(self) -> None:
        ir = complete_ir()
        ir["types"].append({"id": "T:Fixture.Alias", "signature": "global::Fixture.Alias", "origin": "source", "sourcePath": "Api.cs", "layoutEvidence": "unmanaged-layout-oracle"})
        coverage = complete_coverage(ir)
        coverage["types"][1] = {"symbolId": "T:Fixture.Alias", "status": "mapped", "scope": "clr-equivalent", "canonicalId": "T:Fixture.Widget", "reason": "duplicate CLR adapter", "evidence": ["review" ]}
        scope_map = {"schemaVersion": 1, "mappings": [{
            "symbolId": "T:Fixture.Alias", "scope": "clr-equivalent", "canonicalId": "T:Fixture.Widget",
            "capabilityStatus": "reviewed-nonlayout-redirect", "reason": "duplicate CLR adapter",
            "layoutEvidence": {"legacyExtent": "0x4", "canonicalExtent": "0x4", "layoutEquivalent": True, "addedCanonicalFields": []},
            "evidence": ["review"],
        }]}
        self.assertEqual(validate.check_coverage(ir, coverage, scope_map=scope_map), [])

    def test_layout_alias_rejects_extent_mismatch_and_added_fields(self) -> None:
        base = {
            "schemaVersion": 1,
            "mappings": [{
                "symbolId": "T:Legacy.Widget",
                "scope": "clr-equivalent",
                "canonicalId": "T:Canonical.Widget",
                "capabilityStatus": "reviewed-nonlayout-redirect",
                "reason": "reviewed redirect",
                "layoutEvidence": {
                    "legacyExtent": "0x530",
                    "canonicalExtent": "0x538",
                    "layoutEquivalent": False,
                    "addedCanonicalFields": [],
                },
                "evidence": ["obsolete attribute"],
            }],
        }
        findings = validate.check_scope_map(base)
        self.assertTrue(any(item.code == "SCOPE-LAYOUT-ALIAS" for item in findings))

        base["mappings"][0]["layoutEvidence"] = {
            "legacyExtent": "0x14",
            "canonicalExtent": "0x14",
            "layoutEquivalent": True,
            "addedCanonicalFields": ["EntityId"],
        }
        findings = validate.check_scope_map(base)
        self.assertTrue(any(item.code == "SCOPE-ADDED-FIELD-ALIAS" for item in findings))

    def test_reviewed_scope_map_has_explicit_legacy_and_build_capabilities(self) -> None:
        root = Path(__file__).resolve().parents[2]
        scope_map = json.loads((root / "tools/ffxiv-api-validation/scope-map.json").read_text(encoding="utf-8"))
        self.assertEqual(validate.check_scope_map(scope_map), [])
        rows = {item["symbolId"]: item for item in scope_map["mappings"]}
        self.assertEqual(rows["T:AddonCastBarEnemy"]["capabilityStatus"], "required-legacy-descriptor")
        self.assertEqual(rows["T:AddonCastBarEnemy"]["scope"], "native-required")
        self.assertEqual(rows["T:AddonCastBarEnemy.CastBarNodeStruct"]["capabilityStatus"], "reviewed-nonlayout-redirect")
        self.assertEqual(rows["T:FFXIVClientStructs.ThisAssembly"]["capabilityStatus"], "build-only-reviewed")

    def test_changed_ir_hash_fails(self) -> None:
        ir = complete_ir()
        self.assertTrue(any(item.code == "COVERAGE-IR-HASH" for item in validate.check_coverage(ir, complete_coverage(ir), ir_sha256="c" * 64)))

    def test_missing_artifact_and_empty_evidence_fail(self) -> None:
        ir = complete_ir()
        coverage = complete_coverage(ir)
        coverage["types"][0]["evidence"] = []
        with tempfile.TemporaryDirectory() as directory:
            findings = validate.check_coverage(ir, coverage, artifact_root=Path(directory))
        self.assertTrue(any(item.code == "DELIVERY-ARTIFACT" for item in findings))
        self.assertTrue(any(item.code == "DELIVERY-EVIDENCE" for item in findings))

    def test_property_body_cannot_be_declaration(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / "Api.cs"
            source.write_text("public class Widget { public int Value { get { return 1; } } }\n", encoding="utf-8")
            ir = complete_ir()
            ir["members"][0].update({"name": "Value", "kind": "Property", "translation": "declaration", "bodySha256": ""})
            findings = validate.check_source_semantics(ir, root)
            self.assertTrue(any(item.code == "PROPERTY-BODY" for item in findings))

    def test_enum_alias_and_constant_are_not_dropped(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / "Api.cs"
            source.write_text("public enum Flags { None = 0, Alias = 1 } public class C { public const int Number = 4; }\n", encoding="utf-8")
            ir = complete_ir()
            ir["types"] = [{"id": "T:Flags", "signature": "global::Flags", "kind": "enum", "sourcePath": "Api.cs"}, {"id": "T:C", "signature": "global::C", "sourcePath": "Api.cs"}]
            ir["members"] = [{"id": "F:Flags.None", "containingTypeId": "T:Flags", "name": "None", "sourcePath": "Api.cs", "constantValue": "0"}]
            findings = validate.check_source_semantics(ir, root)
            self.assertTrue(any(item.code == "ENUM-MEMBER-DROP" for item in findings))
            self.assertTrue(any(item.code == "CONSTANT-DROP" for item in findings))

    def test_wire_baseline_is_unchanged(self) -> None:
        root = Path(__file__).resolve().parents[2]
        baseline = root / "scripts/ffxiv-api-coverage/wire-abi-baseline.json"
        self.assertEqual(validate.check_wire(baseline, root), [])

    def test_wire_baseline_rejects_changed_hash(self) -> None:
        root = Path(__file__).resolve().parents[2]
        baseline = json.loads((root / "scripts/ffxiv-api-coverage/wire-abi-baseline.json").read_text(encoding="utf-8"))
        baseline["artifacts"][0]["sha256"] = "0" * 64
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "baseline.json"
            path.write_text(json.dumps(baseline), encoding="utf-8")
            self.assertTrue(any(item.code == "WIRE-CHANGED" for item in validate.check_wire(path, root)))

    def test_constructed_generic_witness_links_and_field_types_pass(self) -> None:
        self.assertEqual(validate.check_ir(generic_ir(), None), [])

    def test_generic_argument_erasure_and_missing_witness_fail(self) -> None:
        ir = generic_ir()
        ir["types"][1]["signature"] = "global::Fixture.Leaf<T>"
        ir["closedGenericLayouts"] = []
        findings = validate.check_ir(ir, None)
        self.assertTrue(any(item.code == "GENERIC-ARGUMENT-ERASURE" for item in findings))
        self.assertTrue(any(item.code == "GENERIC-LAYOUT-MISSING" for item in findings))

    def test_generic_duplicate_and_false_definition_size_fail(self) -> None:
        ir = generic_ir()
        ir["types"].append(dict(ir["types"][1]))
        ir["types"][1]["layoutEvidence"] = "copied-from-generic-definition"
        findings = validate.check_ir(ir, None)
        self.assertTrue(any(item.code == "TYPE-DUPLICATE" for item in findings))
        self.assertTrue(any(item.code == "GENERIC-SIZE-GUESS" for item in findings))

    def test_method_return_cannot_be_storage_edge(self) -> None:
        ir = generic_ir()
        ir["types"][0]["dependencyEdges"] = [{"kind": "by-value", "sourceKind": "method-return", "targetId": "T:Fixture.Leaf`1"}]
        self.assertTrue(any(item.code == "STORAGE-EDGE" for item in validate.check_ir(ir, None)))


if __name__ == "__main__":
    unittest.main()
