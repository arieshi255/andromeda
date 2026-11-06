#!/usr/bin/env python3
"""Small deterministic tests for the independent source-alias verifier."""

import importlib.util
import tempfile
import unittest
from pathlib import Path


HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("verify_source_aliases", HERE / "verify_source_aliases.py")
assert SPEC and SPEC.loader
verify = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(verify)


class SourceAliasVerifierTests(unittest.TestCase):
    def test_primitive_canonicalization_matches_emitter_family(self) -> None:
        self.assertEqual(verify.canonical("global::System.Boolean"), "bool")
        self.assertEqual(verify.canonical("System.Int32"), "int")
        self.assertEqual(verify.PRIMITIVES["float"], ("f32", 4, False))

    def test_expression_body_hash_uses_arrow_without_semicolon(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            source = Path(directory) / "Owner.cs"
            source.write_text("public bool IsPrefixTitle => IsPrefix;\n", encoding="utf-8")
            self.assertEqual(verify.body_text(source, 1), "=> IsPrefix")
            self.assertEqual(verify.sha_text(verify.body_text(source, 1)), verify.sha_text("=> IsPrefix"))

    def test_non_arrow_body_fails_closed(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            source = Path(directory) / "Owner.cs"
            source.write_text("public bool IsPrefixTitle { get { return IsPrefix; } }\n", encoding="utf-8")
            with self.assertRaises(RuntimeError):
                verify.body_text(source, 1)


if __name__ == "__main__":
    unittest.main()
