#!/usr/bin/env python3
"""Plan and independently validate an isolated, layout-only legacy candidate."""
from __future__ import annotations

import argparse
import json
from pathlib import Path

from audit_frozen_contracts import SourceFacts, audit, file_hash, framework_facts
from candidate_rust import require
from frozen_contracts import parse_frozen
from validate_candidate_metadata import directory_hash


def facts_from_args(ir: Path, witness: Path, generator: Path, witness_hash: str):
    framework = framework_facts(witness, generator, witness_hash)
    return SourceFacts(json.loads(ir.read_text()), framework), framework


def make_plan(baseline: Path, ir: Path, witness: Path, generator: Path, witness_hash: str) -> dict:
    records = parse_frozen(baseline)
    facts, _ = facts_from_args(ir, witness, generator, witness_hash)
    layouts = {}
    for identifier, record in records.items():
        owner = facts.owners[facts.members[identifier]['containingTypeId']]
        require([owner[k] for k in ('effectiveSize', 'alignment', 'effectiveStride')] ==
                [record['layout'][k] for k in ('pointeeSize', 'pointeeAlignment', 'stride')], 'owner dimension changes exceed field-only repair scope')
        row = {'reference': record['layoutReference'], 'ownerId': owner['id'], 'schemaId': record['layout']['schemaId']}
        key = row['reference']
        require(key not in layouts or layouts[key] == row, 'ambiguous frozen layout owner/schema association')
        layouts[key] = row
    return {'schemaVersion': 1, 'discriminator': 'andromeda.legacy-layout-plan.v1', 'irSha256': file_hash(ir),
            'baselineMetadataSha256': directory_hash(baseline), 'frameworkWitnessSha256': witness_hash,
            'layouts': [layouts[key] for key in sorted(layouts)]}


def validate(candidate: Path, baseline: Path, ir: Path, witness: Path, generator: Path, witness_hash: str, plan_path: Path) -> dict:
    manifest = json.loads((candidate / 'candidate-manifest.json').read_text())
    require(manifest['schemaVersion'] == 1 and manifest['discriminator'] == 'andromeda.legacy-layout-candidate.v1' and manifest['authorized'] is False,
            'legacy candidate discriminator/authorization boundary')
    expected_plan = make_plan(baseline, ir, witness, generator, witness_hash)
    require(json.loads(plan_path.read_text()) == expected_plan, 'legacy layout plan/source correspondence')
    for key, expected in {'irSha256': file_hash(ir), 'baselineMetadataSha256': directory_hash(baseline),
                          'frameworkWitnessSha256': witness_hash, 'planSha256': file_hash(plan_path),
                          'generatorBinarySha256': file_hash(generator),
                          'outputMetadataSha256': directory_hash(candidate / 'metadata')}.items():
        require(manifest[key] == expected, 'legacy candidate provenance: ' + key)
    original = {p.relative_to(baseline): p for p in baseline.rglob('*.rs')}
    output = {p.relative_to(candidate / 'metadata'): p for p in (candidate / 'metadata').rglob('*.rs')}
    require(original.keys() == output.keys(), 'legacy Rust file inventory changed')
    unchanged = []
    for name, source in original.items():
        if not name.name.startswith('layouts_'):
            require(source.read_bytes() == output[name].read_bytes(), 'non-layout Rust file changed: ' + str(name))
            unchanged.append(str(name))
    before = parse_frozen(baseline)
    after = parse_frozen(candidate / 'metadata')
    require(before.keys() == after.keys(), 'legacy binding membership changed')
    facts, framework = facts_from_args(ir, witness, generator, witness_hash)
    source_audit = audit(candidate / 'metadata', ir, framework, source_facts=facts)
    require(source_audit['status'] == 'PASS', 'corrected legacy source audit remains HOLD')
    differences = {}
    for identifier, corrected in after.items():
        old = before[identifier]
        require({k: v for k, v in old.items() if k != 'layout'} == {k: v for k, v in corrected.items() if k != 'layout'},
                'legacy identity/ABI/hash/route/reference changed: ' + identifier)
        owner = facts.owners[facts.members[identifier]['containingTypeId']]
        fields = sorted(facts.fields[owner['id']], key=lambda f: (f['fieldOffset'], f['id']))
        expected = [facts.geometry(field) for field in fields]
        require(corrected['layout']['fields'] == expected, 'legacy canonical ordered field correspondence: ' + identifier)
        require({k: v for k, v in old['layout'].items() if k != 'fields'} ==
                {k: v for k, v in corrected['layout'].items() if k != 'fields'}, 'owner layout/schema identity changed')
        key = corrected['layoutReference']
        if old['layout'] != corrected['layout']:
            differences[key] = {'ownerId': owner['id'], 'sourceFieldIds': [f['id'] for f in fields],
                                'before': old['layout'], 'after': corrected['layout']}
    require(manifest['layoutCount'] == len(expected_plan['layouts']), 'legacy layout count')
    return {'status': 'PASS', 'bindings': len(after), 'layoutCount': len(expected_plan['layouts']),
            'changedLayouts': len(differences), 'byteIdenticalNonLayoutFiles': unchanged,
            'frameworkWitnessSha256': witness_hash, 'sourceAudit': source_audit,
            'layoutDiff': differences, 'nativeExecution': 'not established', 'profileAuthorized': False}


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=('plan', 'validate'))
    for name in ('baseline', 'ir', 'witness', 'generator', 'output'):
        parser.add_argument('--' + name, type=Path, required=True)
    parser.add_argument('--witness-sha256', required=True)
    parser.add_argument('--candidate', type=Path)
    parser.add_argument('--plan', type=Path)
    args = parser.parse_args()
    if args.action == 'plan':
        report = make_plan(args.baseline, args.ir, args.witness, args.generator, args.witness_sha256)
    else:
        require(args.candidate is not None and args.plan is not None, '--candidate/--plan required for validation')
        report = validate(args.candidate, args.baseline, args.ir, args.witness, args.generator, args.witness_sha256, args.plan)
    args.output.write_text(json.dumps(report, indent=2) + '\n')
    print(json.dumps({k: v for k, v in report.items() if k not in ('sourceAudit', 'layoutDiff', 'layouts', 'byteIdenticalNonLayoutFiles')}, indent=2))
