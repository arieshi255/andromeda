#!/usr/bin/env python3
"""Mutation tests against a real emitted supplement, never a zero-test compile."""
from __future__ import annotations

import argparse
import copy
import json
from pathlib import Path
import re
import shutil
import tempfile
import unittest

from candidate_rust import ContractError, parse_metadata
from validate_candidate_metadata import field_geometry, validate, validate_inputs


class CandidateMetadataTests(unittest.TestCase):
    root: Path

    @classmethod
    def setUpClass(cls):
        if not hasattr(cls, 'root'):
            raise unittest.SkipTest('Artifact integration gate: run this script with --candidate OUTPUT')
        repo = Path(__file__).resolve().parents[2]
        base = repo / 'target/plugin-lifecycle/phase3-generator'
        cls.paths = {'ir': base / 'baseline/ir.v2.json', 'coverage': base / 'callback-compatibility/coverage.json',
                     'selection': base / 'metadata-supplement/selection.v1.json',
                     'baseline-routing': base / 'remediation-final/contract/frozen-routing.v1.json',
                     'baseline-semantic': base / 'proof/frozen-semantic-baseline.jsonl',
                     'baseline-metadata': repo / 'andromeda-ffxiv-api/src/native/binding_metadata'}
        cls.clone = repo / '.slim/clonedeps/repos/aers__FFXIVClientStructs'
        cls.manifest = json.loads((cls.root / 'candidate-manifest.json').read_text())
        cls.chat = cls.manifest['selectedIds'] == ["M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureLogModule.PrintMessage(FFXIVClientStructs.FFXIV.Client.UI.Misc.LogInfo,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.Int32,System.Boolean)~System.UInt32"]
        if cls.chat:
            cls.paths['coverage'] = cls.root / 'candidate-replay-coverage.json'
            cls.paths['selection'] = repo / 'scripts/ffxiv-api-coverage/chat-selection.v1.json'
        cls.text = (cls.root / 'candidate-metadata.rs').read_text()
        cls.contracts = parse_metadata(cls.text)

    def test_real_supplement_passes_independent_validation(self):
        self.assertEqual(validate(self.root, self.paths, self.clone)['status'], 'PASS')

    def test_every_numeric_rust_contract_value_is_observed(self):
        count = 0
        pattern = r'(?<![A-Za-z0-9_])(?:0x[0-9a-fA-F_]+|\d+)(?:u\d+|i\d+)?(?![A-Za-z0-9_])'
        for match in re.finditer(pattern, self.text):
            number = re.sub(r'(?:u|i)\d+$', '', match.group())
            suffix = match.group()[len(number):]
            replacement = str(int(number.replace('_', ''), 0) + 1) + suffix
            mutation = self.text[:match.start()] + replacement + self.text[match.end():]
            try:
                result = parse_metadata(mutation)
            except (ContractError, KeyError, ValueError):
                pass
            else:
                self.assertNotEqual(result, self.contracts, match.group())
            count += 1
        self.assertGreater(count, 100 if self.chat else 500, 'the real field/route/hash mutation bodies must run')
        print(f'numeric-contract mutation controls executed: {count}')

    def test_duplicate_or_unknown_rust_items_fail_closed(self):
        for addition in ('\npub struct Binding_5798e28e9281;', '\npub const EXTRA: u32 = 1;', '\nfn ignored() {}'):
            with self.subTest(addition=addition), self.assertRaises((ContractError, KeyError)):
                parse_metadata(self.text + addition)

    def rejected_copy(self, name: str, mutate):
        with tempfile.TemporaryDirectory(prefix='candidate-mutation-', dir='/tmp/opencode') as scratch:
            root = Path(scratch)
            for path in self.root.glob('candidate-*'):
                if path.is_file():
                    shutil.copy2(path, root / path.name)
            modules = root / 'rust/src/native'
            modules.mkdir(parents=True)
            for name_ in ('candidate_metadata.rs', 'candidate_hooks.rs'):
                shutil.copy2(self.root / 'rust/src/native' / name_, modules / name_)
            mutate(root)
            with self.assertRaises((SystemExit, ContractError, KeyError, ValueError), msg=name):
                validate(root, self.paths, self.clone)

    def test_rust_correspondence_and_hook_mutations_are_rejected(self):
        if not self.chat:
            cases = [
                ('return carrier', 'candidate-metadata.rs', 'ValueCarrier::Integer(8)', 'ValueCarrier::Integer(16)'),
                ('hidden return', 'candidate-metadata.rs', 'HiddenReturn::None', 'HiddenReturn::MemberThisFirst'),
                ('module ID', 'candidate-metadata.rs', '0x4646_585f_4d41_494e', '0x4646_585f_4d41_494f'),
                ('receiver adjustment', 'candidate-metadata.rs', 'receiver_adjustment: 0i64', 'receiver_adjustment: 8i64'),
                ('static length', 'candidate-metadata.rs', 'length: 13784u64', 'length: 8u64'),
                ('hook ABI', 'candidate-hooks.rs', '-> u8', '-> u16'),
                ('hook linkage', 'candidate-hooks.rs', 'type Function = Binding_bd062a609896Fn;', 'type Function = Binding_21b1ff199ed6Fn;'),
            ]
        else:
            hook = (self.root / 'candidate-hooks.rs').read_text()
            marker = re.search(r'type Function = (Binding_[a-f0-9]{12})Fn;', hook)
            self.assertIsNotNone(marker)
            cases = [
                ('LogInfo carrier', 'candidate-metadata.rs', 'ValueCarrier::Integer(16)', 'ValueCarrier::Integer(8)'),
                ('hidden return', 'candidate-metadata.rs', 'HiddenReturn::None', 'HiddenReturn::MemberThisFirst'),
                ('module ID', 'candidate-metadata.rs', '0x4646_585f_4d41_494e', '0x4646_585f_4d41_494f'),
                ('hook ABI', 'candidate-hooks.rs', '-> u32', '-> u16'),
                ('hook linkage', 'candidate-hooks.rs', marker.group(0), 'type Function = Binding_000000000000Fn;'),
            ]
        for name, filename, old, new in cases:
            def mutate(root, filename=filename, old=old, new=new):
                path = root / filename
                text = path.read_text()
                self.assertIn(old, text)
                path.write_text(text.replace(old, new, 1))
            with self.subTest(name=name):
                self.rejected_copy(name, mutate)

    def test_stale_ir_provenance_is_rejected(self):
        manifest = copy.deepcopy(self.manifest)
        manifest['irSha256'] = '0' * 64
        with self.assertRaisesRegex(SystemExit, 'provenance hash: ir'):
            validate_inputs(manifest, self.paths, self.clone)

    def test_ir_field_disagreement_is_rejected_independently(self):
        manifest = copy.deepcopy(self.manifest)
        manifest['records'][0]['layout']['fields'][0]['width'] = 7
        with self.assertRaisesRegex(SystemExit, 'independently derived field contract differs'):
            validate_inputs(manifest, self.paths, self.clone)

    def test_closed_inline_array_is_counted_once(self):
        field = {'id': 'F:array', 'typeShape': 'Array', 'isPointer': False, 'type': 'Array', 'fixedLength': 260}
        array = {'kind': 'struct', 'isGenericInstance': True, 'effectiveSize': 520, 'alignment': 1,
                 'effectiveStride': 520, 'attributes': ['System.Runtime.CompilerServices.InlineArrayAttribute(260)']}
        self.assertEqual(field_geometry(field, {'Array': array}), (520, 1, 520, 'bytes'))
        array['attributes'] = []
        with self.assertRaisesRegex(SystemExit, 'ambiguous fixed-array field evidence'):
            field_geometry(field, {'Array': array})


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--candidate', required=True, type=Path)
    args = parser.parse_args()
    CandidateMetadataTests.root = args.candidate.resolve()
    unittest.main(argv=[__file__], verbosity=2)
