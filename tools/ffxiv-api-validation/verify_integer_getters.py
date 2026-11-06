#!/usr/bin/env python3
"""Source-bound integer getter fixtures, Windows execution and negative controls."""
import argparse
import copy
import hashlib
import itertools
import json
from pathlib import Path
import re
import shutil

from verify_bitmask_predicates import sliced, digest
from verify_source_aliases import body_text, source_field_declaration, generator_command, run_command, PRIMITIVES


def signed(value, bits):
    return (value + (1 << (bits - 1))) % (1 << bits) - (1 << (bits - 1))


# Independent source expressions and mathematical expectations, not IR evaluation.
CASES = {
    'AstralStacks': ('ElementStance <= 0 ? 0 : ElementStance', lambda x: max(x, 0)),
    'UmbralStacks': ('ElementStance >= 0 ? 0 : ElementStance * -1', lambda x: max(-x, 0)),
    'EukrasiaActive': ('Eukrasia > 0', lambda x: x > 0),
    'ExpandedHoldMapValue': ('ExpandedHoldMapValueLR > 0x0 ? ExpandedHoldMapValueLR : ExpandedHoldMapValueRL', lambda x, y: x if x > 0 else y),
    'IsActive': ('Active != 0', lambda x: x != 0),
    'CanReturn': ('Timeout == 0', lambda x: x == 0),
    'IsBonusReward': ('Bonus != 0', lambda x: x != 0),
    'IsTurnInAvailable': ('TurnInAvailable == 0', lambda x: x == 0),
    'Present': ('ListingId != 0', lambda x: x != 0),
    'IsEmpty': ('CommandId == 0', lambda x: x == 0),
    'CurrentEntryIndex': ('Current < 0 ? -1 : (int)(Head + Current & (Tail - 1))', lambda current, head, tail: -1 if current < 0 else signed(signed(head + current, 64) & signed(tail - 1, 64), 32)),
    'AddB': ('(short)((short)((AddRGBBitfield >> 22) & 0x3FF) - 255)', lambda x: ((x >> 22) & 1023) - 255),
    'AddG': ('(short)((short)((AddRGBBitfield >> 10) & 0xFFF) - 255)', lambda x: ((x >> 10) & 4095) - 255),
    'AddR': ('(short)((short)(AddRGBBitfield & 0x3FF) - 255)', lambda x: (x & 1023) - 255),
    'BackgroundColor': ('LinkColor & 0xFFFFFF | 0x40000000', lambda x: (x & 0xffffff) | 0x40000000),
}


def harness(output, rows):
    native = output / 'rust/src/native'
    modules = [f'#[path = "{p.resolve()}"] pub mod {p.parent.name};' for p in sorted(native.glob('*/mod.rs')) if p.parent.name != 'support']
    coverage = {m['id']: m for m in json.loads((output / 'coverage.json').read_text())['members']}
    code = ['#![allow(dead_code, unused_imports, unused_parens)]', 'mod native {', *modules, '}']
    for i, row in enumerate(rows):
        member = row['member']; name = member['name'][4:]
        cov = coverage[member['id']]
        assert cov['status'] == 'emitted' and cov['reason'] == 'exact-source-integer-getter', cov
        suffix = hashlib.sha256(member['id'].encode()).hexdigest()[:10] + '_from_bytes'
        found = [m[1] for p in native.rglob('*.rs') for m in re.finditer(r'pub fn (\w+_' + suffix + r')\(', p.read_text())]
        assert len(found) == 1
        method = cov['rustPath'] + '::' + found[0]
        fields = list({f['id']: f for f in row['fields']}.values())
        domains = []
        for field in fields:
            rust, size, _ = PRIMITIVES[field['type']]
            bits = size * 8; is_signed = rust.startswith('i')
            if bits == 8:
                values = range(-128, 128) if is_signed else range(256)
            else:
                values = [0, 1, 2, 255, 256, (1 << (bits - int(is_signed))) - 1]
                values += [-1, -2, -(1 << (bits - 1))] if is_signed else [1 << (bits - 1), 0xaaaaaaaa, 0x55555555]
            if name in ('AddB', 'AddG', 'AddR'):
                shift, mask = {'AddB': (22, 1023), 'AddG': (10, 4095), 'AddR': (0, 1023)}[name]
                values = [v << shift for v in range(mask + 1)] + [0xffffffff]
            domains.append(values)
        extent = max(f['fieldOffset'] + PRIMITIVES[f['type']][1] for f in fields)
        result_type = 'bool' if member['type'] == 'bool' else PRIMITIVES[member['type']][0]
        code.append(f'#[test] fn integer_{i}() {{ let mut bytes = [0xa5u8; {extent + 1}];')
        # A table keeps Rust's compilation workload bounded while testing every value.
        entries = []
        for values in itertools.product(*domains):
            expected = CASES[name][1](*values)
            literals = [f'{v}{PRIMITIVES[f["type"]][0]}' for f, v in zip(fields, values)]
            literals.append(str(expected).lower() if result_type == 'bool' else f'{expected}{result_type}')
            entries.append('(' + ','.join(literals) + ')')
        names = [f'v{j}' for j in range(len(fields))]
        code.append('for (' + ','.join(names + ['expected']) + ') in [' + ','.join(entries) + '] {')
        for j, f in enumerate(fields):
            offset = f['fieldOffset']; size = PRIMITIVES[f['type']][1]
            code.append(f'bytes[{offset}..{offset + size}].copy_from_slice(&v{j}.to_le_bytes());')
        code.append(f'assert_eq!({method}(&bytes), Some(expected)); }}')
        code.append(f'assert_eq!({method}(&[]), None);')
        if name == 'ExpandedHoldMapValue':
            code.append(f'bytes[1800..1804].copy_from_slice(&1u32.to_le_bytes()); assert_eq!({method}(&bytes[..1804]), Some(1));')
        code.append(f'println!("INTEGER_BODY_{i}_EXECUTED"); }}')
    return '\n'.join(code)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('ir', 'clone', 'generator', 'output'):
        parser.add_argument('--' + name, type=Path, required=True)
    args = parser.parse_args(); args.output.mkdir(parents=True, exist_ok=False)
    report = {'passed': False, 'commands': [], 'hashes': {str(p): digest(p) for p in (args.ir, args.generator, Path(__file__))}}
    def run(cmd, name, cwd=None):
        result = run_command(cmd, cwd or Path.cwd(), args.output / name, 180)
        report['commands'].append(result)
        return result
    try:
        ir = json.loads(args.ir.read_text())
        members = {m['id']: m for m in ir['members']}; types = {t['id']: t for t in ir['types']}
        rows = []
        for body in ir['nativeHelperBodies']:
            m = members[body['memberId']]
            if m['name'][4:] not in CASES or not m['name'].startswith('get_') or body['status'] != 'supported':
                continue
            path = args.clone / m['sourcePath']
            expression = body_text(path, m['sourceLine'])
            if expression.strip() != '=> ' + CASES[m['name'][4:]][0]:
                continue
            owner = types[m['containingTypeId']]
            fields = [members[n['fieldId']] for n in body['nodes'] if n['kind'] == 'field-read']
            assert digest(path) == m['sourceSha256'] == owner['sourceSha256']
            assert hashlib.sha256(expression.encode()).hexdigest() == m['bodySha256'] == body['bodySha256']
            for f in fields:
                assert f['sourceSha256'] == digest(path) and f['sourcePath'] == m['sourcePath']
                assert source_field_declaration(path, f['sourceLine'], f['name'], f['type']) == f['fieldOffset']
            rows.append(dict(member=m, owner=owner, fields=fields, body=body))
        assert len(rows) == 15
        commit = run(['git', 'rev-parse', 'HEAD'], 'clone-commit', args.clone)
        assert commit['exit'] == 0 and commit['stdout'].strip() == ir['cloneCommit']
        small = sliced(ir, rows); del ir
        inp = args.output / 'slice.json'; inp.write_text(json.dumps(small))
        report['sliceSha256'] = digest(inp); report['members'] = [r['member']['id'] for r in rows]
        output = args.output / 'candidate'
        assert run(generator_command(args.generator, inp, output, args.clone), 'emit')['exit'] == 0
        def execute(dest, label):
            source = args.output / (label + '.rs'); source.write_text(harness(dest, rows))
            exe = args.output / (label + '.exe')
            assert run(['rustc', '--edition=2021', '--test', '--target=x86_64-pc-windows-gnu', str(source), '-o', str(exe)], label + '-compile')['exit'] == 0
            return run(['wine', str(exe), '--nocapture'], label + '-execute')
        result = execute(output, 'runtime')
        assert result['exit'] == 0 and all(f'INTEGER_BODY_{i}_EXECUTED' in result['stdout'] for i in range(15))
        mutant = args.output / 'mutant'; shutil.copytree(output, mutant)
        target = next(r for r in rows if r['member']['name'] == 'get_CurrentEntryIndex')
        suffix = hashlib.sha256(target['member']['id'].encode()).hexdigest()[:10] + '_from_bytes'
        file = next(p for p in (mutant / 'rust/src/native').rglob('*.rs') if suffix in p.read_text())
        text = file.read_text(); assert '.wrapping_add(' in text
        file.write_text(text.replace('.wrapping_add(', '.wrapping_sub('))
        failed = execute(mutant, 'mutant')
        assert failed['exit'] == 101 and 'assertion `left == right` failed' in failed['stderr']
        report['bodyMutationDetected'] = True
        report['rejectedMutations'] = []
        for mutation in ('checked', 'wrapping', 'cycle', 'extra', 'offset', 'hash'):
            changed = copy.deepcopy(small)
            body = next(b for b in changed['nativeHelperBodies'] if b['memberId'] == target['member']['id'])
            operation = next(n for n in body['nodes'] if n['kind'] == 'binary-Add')
            if mutation == 'checked': operation['checked'] = True
            if mutation == 'wrapping': operation['wrappingIntent'] = 'none'
            if mutation == 'cycle': operation['children'][0] = '0'
            if mutation == 'extra': body['nodes'].append(dict(operation, nodeId='unreachable'))
            if mutation == 'hash': body['bodySha256'] = '0' * 64
            if mutation == 'offset':
                next(m for m in changed['members'] if m['id'] == target['fields'][0]['id'])['fieldOffsetVerified'] = False
            path = args.output / (mutation + '.json'); path.write_text(json.dumps(changed))
            dest = args.output / mutation
            assert run(generator_command(args.generator, path, dest, args.clone), 'negative-' + mutation)['exit'] == 0
            row = next(m for m in json.loads((dest / 'coverage.json').read_text())['members'] if m['id'] == target['member']['id'])
            assert row['status'] == 'rejected', row
            report['rejectedMutations'].append(mutation)
        report['passed'] = True
    finally:
        (args.output / 'summary.json').write_text(json.dumps(report, indent=2))
    print(json.dumps({k: v for k, v in report.items() if k != 'commands'}, indent=2))


if __name__ == '__main__':
    main()
