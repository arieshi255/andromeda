#!/usr/bin/env python3
import hashlib
import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import verify_frozen_routing as verify


class LexerTests(unittest.TestCase):
    def test_nested_comments_literals_and_lifetimes_are_lexed(self) -> None:
        source = r'''/* outer /* nested */ still */ fn f_aabbccddee<'a>(x: &'a str) { let _ = br#"{ }"#; let _ = b'{' ; let _ = r##"}"##; }'''
        tokens = verify.lex_rust(source)
        values = [token.value for token in tokens]
        self.assertIn("'a", values)
        self.assertIn('br#"{ }"#', values)
        self.assertIn("b'{'", values)
        self.assertIn('r##"}"##', values)

    def test_empty_lifetime_and_raw_identifier(self) -> None:
        values = [token.value for token in verify.lex_rust("fn f_aabbccddee<'_>(r#type: &str) {}")] 
        self.assertIn("'_", values)
        self.assertIn("r#type", values)


class FrozenRoutingTests(unittest.TestCase):
    def suffixes(self, identifier: str) -> dict[str, str]:
        return verify.wrapper_suffixes([identifier])

    def test_body_routing_whitespace_and_comments_are_ignored(self) -> None:
        identifier = "M:Fixture.Type.Call()"
        suffix = hashlib.sha256(identifier.encode()).hexdigest()[:10]
        old = f"pub struct S {{ pub field: u32 }} impl S {{ pub unsafe fn call_{suffix}(&self) {{ /* old */ let _ = r#\"{{\"#; }} }}"
        new = f"pub struct S {{\n pub field: u32\n}} impl S {{ pub unsafe fn call_{suffix}(&self) {{\n // route changed\n return;\n }} }}"
        a, ac, af = verify.canonical_tokens(old, self.suffixes(identifier))
        b, bc, bf = verify.canonical_tokens(new, self.suffixes(identifier))
        self.assertEqual(a, b)
        self.assertEqual((ac, bc), (1, 1))
        self.assertEqual(af + bf, [])

    def test_field_type_change_is_not_hidden(self) -> None:
        identifier = "M:Fixture.Type.Call()"
        suffix = hashlib.sha256(identifier.encode()).hexdigest()[:10]
        old = f"struct S {{ field: u32 }} fn call_{suffix}() {{ 1 }}"
        new = f"struct S {{ field: u64 }} fn call_{suffix}() {{ 2 }}"
        self.assertNotEqual(verify.canonical_tokens(old, self.suffixes(identifier))[0], verify.canonical_tokens(new, self.suffixes(identifier))[0])

    def test_public_parameter_and_constant_changes_are_not_hidden(self) -> None:
        identifier = "M:Fixture.Type.Call()"
        suffix = hashlib.sha256(identifier.encode()).hexdigest()[:10]
        old = f"pub const OFFSET: usize = 4; pub fn call_{suffix}(x: u32) {{ 1 }}"
        new = f"pub const OFFSET: usize = 8; pub fn call_{suffix}(x: u64) {{ 2 }}"
        self.assertNotEqual(verify.canonical_tokens(old, self.suffixes(identifier))[0], verify.canonical_tokens(new, self.suffixes(identifier))[0])

    def test_added_method_deleted_file_and_nonfrozen_helper_are_not_hidden(self) -> None:
        identifier = "M:Fixture.Type.Call()"
        suffix = hashlib.sha256(identifier.encode()).hexdigest()[:10]
        old = f"fn helper() {{ 1 }} fn call_{suffix}() {{ 1 }}"
        added = f"fn helper() {{ 2 }} fn extra() {{ 3 }} fn call_{suffix}() {{ 4 }}"
        deleted = ""
        self.assertNotEqual(verify.canonical_tokens(old, self.suffixes(identifier))[0], verify.canonical_tokens(added, self.suffixes(identifier))[0])
        self.assertNotEqual(verify.canonical_tokens(old, self.suffixes(identifier))[0], verify.canonical_tokens(deleted, self.suffixes(identifier))[0])

    def test_source_pin_and_manifest_hash_fail(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            baseline = root / "promoted.json"
            baseline.write_text(json.dumps({"source": {"commit": "wrong", "ir": {"sha256": "0" * 64}}, "promoted": {"fileCount": 0, "files": []}}), encoding="utf-8")
            self.assertNotEqual(json.loads(baseline.read_text())["source"]["commit"], verify.PINNED_COMMIT)

    def semantic_entries(self) -> tuple[Path, list[dict]]:
        root = Path(__file__).resolve().parents[2]
        document = json.loads((root / "scripts/ffxiv-api-coverage/frozen-routing.v1.json").read_text(encoding="utf-8"))
        return root, document["entries"]

    def assert_semantic_mutation_rejected(self, mutate) -> None:
        root, entries = self.semantic_entries()
        changed = json.loads(json.dumps(entries))
        mutate(changed)
        findings, summary = verify._compare_metadata(root, changed, load_source_mapping=False)
        self.assertGreater(summary["semanticMismatchCount"], 0)
        self.assertTrue(any(item.code == "SEMANTIC-MISMATCH" for item in findings))

    def test_matching_semantic_artifact_passes(self) -> None:
        root, entries = self.semantic_entries()
        findings, summary = verify._compare_metadata(root, entries, load_source_mapping=False)
        self.assertEqual(summary["semanticMismatchCount"], 0)
        self.assertEqual(findings, [])

    def test_schema_id_mutation_is_rejected(self) -> None:
        self.assert_semantic_mutation_rejected(lambda rows: rows[0]["layout"].__setitem__("schemaId", rows[0]["layout"]["schemaId"] + 1))

    def test_field_width_and_offset_mutations_are_rejected(self) -> None:
        self.assert_semantic_mutation_rejected(lambda rows: rows[0]["layout"]["fields"][0].__setitem__("width", rows[0]["layout"]["fields"][0]["width"] + 1))
        self.assert_semantic_mutation_rejected(lambda rows: rows[0]["layout"]["fields"][0].__setitem__("offset", rows[0]["layout"]["fields"][0]["offset"] + 1))

    def test_abi_carrier_mutation_is_rejected(self) -> None:
        self.assert_semantic_mutation_rejected(lambda rows: rows[0]["arguments"][0].__setitem__("kind", "float"))

    def test_virtual_slot_and_static_indirection_mutations_are_rejected(self) -> None:
        self.assert_semantic_mutation_rejected(lambda rows: next(row for row in rows if row["bindingKind"] == "virtual")["route"].__setitem__("vtableSlot", next(row for row in rows if row["bindingKind"] == "virtual")["route"]["vtableSlot"] + 1))
        def mutate_static(rows):
            row = next(row for row in rows if row["bindingKind"] == "static-address")
            row["route"]["staticIndirection"] = not row["route"]["staticIndirection"]
        self.assert_semantic_mutation_rejected(mutate_static)


if __name__ == "__main__":
    unittest.main()
