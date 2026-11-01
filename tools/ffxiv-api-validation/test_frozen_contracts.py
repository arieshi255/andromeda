#!/usr/bin/env python3
"""Positive and negative controls for the full frozen-value/source audit."""
from __future__ import annotations

import argparse
import copy
import gc
from pathlib import Path
import shutil
import tempfile
import unittest
import weakref

from audit_frozen_contracts import SourceFacts, audit
from candidate_rust import ContractError
from frozen_contracts import parse_frozen


class FrozenContractsTests(unittest.TestCase):
    metadata = Path(__file__).resolve().parents[2] / 'andromeda-ffxiv-api/src/native/binding_metadata'
    ir: Path

    @classmethod
    def setUpClass(cls):
        if not hasattr(cls, 'ir'):
            raise unittest.SkipTest('Run the artifact audit gate with --ir IR')
        cls.records = parse_frozen(cls.metadata)
        cls.report = audit(cls.metadata, cls.ir)

    def test_every_frozen_abi_callback_hash_and_route_is_compared(self):
        self.assertEqual(self.report['counts']['abiRows'], 2831)
        self.assertEqual(self.report['counts']['routeRows'], 2831)
        self.assertFalse([f for f in self.report['findings'] if f['section'] in ('abi', 'route')])
        self.assertFalse([f for f in self.report['unavailable'] if f['section'] == 'abi'])
        self.assertEqual(sum(bool(r['abi']['callbacks']) for r in self.records.values()), 7)

    def test_real_frozen_layout_defects_do_not_become_a_pass(self):
        self.assertEqual(self.report['status'], 'HOLD')
        bounds = [f for f in self.report['findings'] if f['section'] == 'frozen-field-out-of-bounds']
        self.assertEqual(len(bounds), 333)
        self.assertTrue(all(f['rust']['offset'] + f['rust']['width'] > f['ownerSize'] for f in bounds))
        self.assertGreater(self.report['counts']['aliasOrderQualifications'], 0)

    def rejected_copy(self, filename: str, old: str, new: str):
        with tempfile.TemporaryDirectory(prefix='frozen-contract-negative-', dir='/tmp/opencode') as directory:
            root = Path(directory) / 'metadata'
            shutil.copytree(self.metadata, root)
            path = root / filename
            text = path.read_text()
            self.assertIn(old, text)
            path.write_text(text.replace(old, new, 1))
            with self.assertRaises((ContractError, KeyError, ValueError)):
                parse_frozen(root)

    def test_registry_omission_rejected(self):
        self.rejected_copy('profile_entries.rs', 'super::entries_000::ENTRY_d008b05ce903,', '')

    def test_wrong_spec_entry_reference_rejected(self):
        self.rejected_copy('entries_000.rs', 'super::specs_000::ABI_d008b05ce903', 'super::specs_000::ABI_a03f77a815e1')

    def test_wrong_module_reference_rejected(self):
        self.rejected_copy('entries_000.rs', 'module_id: super::PINNED_MODULE_ID', 'module_id: 0u64')

    def test_unknown_data_is_not_silently_ignored(self):
        self.rejected_copy('layouts_000.rs', 'use crate::native::support::', 'pub fn unsupported() {}\nuse crate::native::support::')

    def test_win64_integer_aggregate_rules_have_positive_and_negative_controls(self):
        ir = {'types': [{'id': 'T:word', 'signature': 'Word', 'kind': 'struct', 'effectiveSize': 8, 'alignment': 8}],
              'members': [{'id': 'F:word', 'containingTypeId': 'T:word', 'kind': 'Field', 'isStatic': False,
                           'constantValue': None, 'type': 'ulong', 'typeShape': 'ulong', 'isPointer': False,
                           'fixedLength': None}]}
        facts = SourceFacts(ir)
        self.assertEqual(facts.carrier('Word', 'Word'), {'kind': 'integer', 'width': 64, 'alignment': None})
        self.assertEqual(facts.carrier('Word', 'Word', member_return=True), {'kind': 'aggregate', 'width': 8, 'alignment': 8})
        invalid = copy.deepcopy(ir)
        invalid['types'][0]['effectiveSize'] = None
        with self.assertRaises(ContractError):
            SourceFacts(invalid).carrier('Word', 'Word')
        invalid = copy.deepcopy(ir)
        invalid['members'][0]['type'] = invalid['members'][0]['typeShape'] = 'double'
        with self.assertRaisesRegex(ContractError, 'non-integer aggregate storage'):
            SourceFacts(invalid).carrier('Word', 'Word')

    def test_audit_cache_does_not_retain_source_ir_instances(self):
        ir = {'types': [{'id': 'T:word', 'signature': 'Word', 'kind': 'struct'}],
              'members': [{'id': 'F:word', 'containingTypeId': 'T:word', 'kind': 'Field', 'isStatic': False,
                           'constantValue': None, 'type': 'ulong', 'typeShape': 'ulong', 'isPointer': False,
                           'fixedLength': None}]}
        facts = SourceFacts(ir)
        self.assertTrue(facts.integer_storage('Word'))
        reference = weakref.ref(facts)
        del facts
        gc.collect()
        self.assertIsNone(reference(), 'an aggregate cache must not retain the entire source IR')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--ir', required=True, type=Path)
    args = parser.parse_args()
    FrozenContractsTests.ir = args.ir.resolve()
    unittest.main(argv=[__file__], verbosity=2)
