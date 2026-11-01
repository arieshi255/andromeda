#!/usr/bin/env python3
"""Execute the real layout-only candidate gate and adversarial mutations."""
from __future__ import annotations

import argparse
import json
from pathlib import Path
import re
import shutil
import tempfile
import unittest

from audit_frozen_contracts import framework_facts
from candidate_rust import ContractError
from legacy_layout_candidate import validate
from validate_candidate_metadata import directory_hash


class LegacyLayoutCandidateTests(unittest.TestCase):
    options: dict

    @classmethod
    def setUpClass(cls):
        if not hasattr(cls, 'options'):
            raise unittest.SkipTest('Artifact integration gate: provide candidate and witness arguments')

    def check(self, candidate=None, witness=None):
        args = self.options
        return validate(candidate or args['candidate'], args['baseline'], args['ir'], witness or args['witness'],
                        args['generator'], args['witness_sha256'], args['plan'])

    def test_actual_corrected_candidate_passes_full_correspondence(self):
        result = self.check()
        self.assertEqual(result['status'], 'PASS')
        self.assertEqual(result['bindings'], 2831)
        self.assertEqual(result['layoutCount'], 636)
        self.assertEqual(result['sourceAudit']['counts']['fieldContracts'], 10364)
        self.assertEqual(result['sourceAudit']['unavailable'], [])
        self.assertGreater(result['changedLayouts'], 0)
        self.assertFalse(result['profileAuthorized'])

    def mutate(self, filename, old, new, expected_message):
        with tempfile.TemporaryDirectory(prefix='legacy-layout-negative-', dir='/tmp/opencode') as directory:
            candidate = Path(directory) / 'candidate'
            shutil.copytree(self.options['candidate'], candidate)
            path = candidate / 'metadata' / filename
            text = path.read_text()
            self.assertIn(old, text)
            path.write_text(text.replace(old, new, 1))
            # Deliberately update the output hash. Rejection must come from
            # independent source/preservation checks, not merely a stale digest.
            manifest_path = candidate / 'candidate-manifest.json'
            manifest = json.loads(manifest_path.read_text())
            manifest['outputMetadataSha256'] = directory_hash(candidate / 'metadata')
            manifest_path.write_text(json.dumps(manifest))
            with self.assertRaisesRegex(ContractError, expected_message):
                self.check(candidate)

    def test_old_doubled_inline_array_is_rejected_even_with_updated_output_hash(self):
        self.mutate('layouts_000.rs', 'FieldContract::new(292u32, 96u32, 1u32, 96u32, FieldKind::Bytes)',
                    'FieldContract::new(292u32, 2304u32, 1u32, 96u32, FieldKind::Bytes)', 'source audit remains HOLD')

    def test_old_enum_width_is_rejected(self):
        self.mutate('layouts_000.rs', 'FieldContract::new(108u32, 4u32, 4u32, 4u32, FieldKind::Aggregate)',
                    'FieldContract::new(108u32, 1u32, 1u32, 1u32, FieldKind::Aggregate)', 'source audit remains HOLD')

    def test_alias_order_is_not_mistaken_for_exact_canonical_correspondence(self):
        first = 'FieldContract::new(0u32, 160u32, 8u32, 160u32, FieldKind::Aggregate)'
        second = 'FieldContract::new(0u32, 104u32, 8u32, 104u32, FieldKind::Aggregate)'
        self.mutate('layouts_000.rs', first + ', ' + second, second + ', ' + first, 'canonical ordered field correspondence')

    def test_abi_or_route_changes_are_not_authorized_by_layout_repair(self):
        self.mutate('entries_000.rs', 'slot: 0u32', 'slot: 1u32', 'non-layout Rust file changed')
        self.mutate('specs_000.rs', 'ValueCarrier::Integer(8)', 'ValueCarrier::Integer(16)', 'non-layout Rust file changed')

    def test_schema_identity_is_not_silently_changed(self):
        text = (self.options['candidate'] / 'metadata/layouts_000.rs').read_text()
        match = re.search(r'LayoutContract::new\((\d+)u64,', text)
        self.assertIsNotNone(match)
        old = match.group()
        new = f'LayoutContract::new({int(match.group(1)) + 1}u64,'
        self.mutate('layouts_000.rs', old, new, 'layout/schema identity changed')

    def test_stale_framework_witness_is_rejected(self):
        args = self.options
        with tempfile.TemporaryDirectory(prefix='framework-witness-negative-', dir='/tmp/opencode') as directory:
            witness = Path(directory) / 'witness.json'
            data = json.loads(args['witness'].read_text())
            data['types'][0]['observation']['size'] += 4
            witness.write_text(json.dumps(data))
            with self.assertRaisesRegex(ContractError, 'stale framework witness'):
                framework_facts(witness, args['generator'], args['witness_sha256'])


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('candidate', 'baseline', 'ir', 'witness', 'generator', 'plan'):
        parser.add_argument('--' + name, type=Path, required=True)
    parser.add_argument('--witness-sha256', required=True)
    LegacyLayoutCandidateTests.options = vars(parser.parse_args())
    unittest.main(argv=[__file__], verbosity=2)
