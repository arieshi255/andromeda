#!/usr/bin/env python3
"""Verify source-bound binary32 calculations through Windows GNU and Wine."""
import argparse
import copy
import hashlib
import itertools
import json
import math
from pathlib import Path
import random
import re
import shutil
import struct

from verify_bitmask_predicates import digest, sliced
from verify_source_aliases import body_text, source_field_declaration, generator_command, run_command


def f32(x):
    try:
        return struct.unpack('<f', struct.pack('<f', x))[0]
    except OverflowError:
        return math.copysign(math.inf, x)


def bits(x):
    return struct.unpack('<I', struct.pack('<f', x))[0]


def number(x):
    return struct.unpack('<f', struct.pack('<I', x))[0]


def samples(row):
    fields = list({f['id']: f for f in row['fields']}.values())
    if row['owner']['name'] == 'AddonExp':
        values = [0, 1, 3, 100, 16777215, 16777216, 16777217, 2147483647, 4294967295]
        for a, b in itertools.product(values, repeat=2):
            expected = math.nan if a == b == 0 else math.inf if b == 0 else f32(f32(f32(a) / f32(b)) * 100)
            yield [a, b], expected
    else:
        domain = [0, 0x80000000, 1, 0x007fffff, 0x00800000, 0x3f800000, 0xbf800000,
                  0x3f800001, 0x4b800000, 0x7f7fffff, 0xff7fffff, 0x7f800000, 0xff800000, 0x7fc01234]
        rng = random.Random(521)
        vectors = [[x] * len(fields) for x in domain]
        vectors += [[rng.choice(domain) for _ in fields] for _ in range(120)]
        vectors += [[rng.getrandbits(32) for _ in fields] for _ in range(120)]
        vectors += [[bits(float(i + 2)) for i in range(len(fields))]]
        for values in vectors:
            terms = [f32(number(x) * number(x)) for x in values]
            total = terms[0]
            for term in terms[1:]:
                total = f32(total + term)
            yield values, total


def harness(output, rows):
    native = output / 'rust/src/native'
    coverage = {m['id']: m for m in json.loads((output / 'coverage.json').read_text())['members']}
    code = ['#![allow(dead_code, unused_imports, unused_parens)]', 'mod native {']
    code += [f'#[path = "{p.resolve()}"] pub mod {p.parent.name};' for p in sorted(native.glob('*/mod.rs')) if p.parent.name != 'support']
    code += ['}']
    for i, row in enumerate(rows):
        member = row['member']; cov = coverage[member['id']]
        assert cov['status'] == 'emitted' and cov['reason'] == 'exact-source-float-getter', cov
        suffix = hashlib.sha256(member['id'].encode()).hexdigest()[:10] + '_from_bytes'
        found = [m[1] for p in native.rglob('*.rs') for m in re.finditer(r'pub fn (\w+_' + suffix + r')\(', p.read_text())]
        assert len(found) == 1
        method = cov['rustPath'] + '::' + found[0]
        fields = list({f['id']: f for f in row['fields']}.values())
        extent = max(f['fieldOffset'] + 4 for f in fields)
        code.append(f'#[test] fn float_{i}() {{ let mut bytes = [0xa5u8; {extent + 1}];')
        entries = [f'([{",".join(str(x) + "u32" for x in values)}], {bits(expected)}u32)' for values, expected in samples(row)]
        code.append('for (values, expected) in [' + ','.join(entries) + '] {')
        for j, f in enumerate(fields):
            offset = f['fieldOffset']
            code.append(f'bytes[{offset}..{offset + 4}].copy_from_slice(&values[{j}].to_le_bytes());')
        code.append(f'let actual = {method}(&bytes).unwrap(); if f32::from_bits(expected).is_nan() {{ assert!(actual.is_nan()); }} else {{ assert_eq!(actual.to_bits(), expected); }} }}')
        code.append(f'assert_eq!({method}(&bytes[..{extent - 1}]), None); assert_eq!({method}(&[]), None);')
        code.append(f'println!("FLOAT_BODY_{i}_EXECUTED"); }}')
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
        ir = json.loads(args.ir.read_text()); members = {m['id']: m for m in ir['members']}; types = {t['id']: t for t in ir['types']}
        rows = []
        for body in ir['nativeHelperBodies']:
            m = members[body['memberId']]; owner = types[m['containingTypeId']]
            if (owner['name'], m['name']) not in [('AddonExp', 'get_CurrentExpPercent')] + [(n, 'get_SqrMagnitude') for n in ('Quaternion', 'Vector2', 'Vector3', 'Vector4')]:
                continue
            fields = [members[n['fieldId']] for n in body['nodes'] if n['kind'] == 'field-read']
            expected = '(float)CurrentExp / RequiredExp * 100' if owner['name'] == 'AddonExp' else ' + '.join(f'{n} * {n}' for n in ['X', 'Y', 'Z', 'W'][:len({f['id'] for f in fields})])
            path = args.clone / m['sourcePath']; expression = body_text(path, m['sourceLine'])
            assert expression.strip() == '=> ' + expected
            assert digest(path) == m['sourceSha256'] == owner['sourceSha256']
            assert hashlib.sha256(expression.encode()).hexdigest() == m['bodySha256'] == body['bodySha256']
            for f in fields:
                assert f['sourceSha256'] == digest(path) and f['sourcePath'] == m['sourcePath']
                assert source_field_declaration(path, f['sourceLine'], f['name'], f['type']) == f['fieldOffset']
            rows.append(dict(member=m, owner=owner, fields=fields, body=body))
        assert len(rows) == 5
        commit = run(['git', 'rev-parse', 'HEAD'], 'clone-commit', args.clone)
        assert commit['exit'] == 0 and commit['stdout'].strip() == ir['cloneCommit']
        small = sliced(ir, rows); del ir
        inp = args.output / 'slice.json'; inp.write_text(json.dumps(small)); report['sliceSha256'] = digest(inp)
        report['members'] = [r['member']['id'] for r in rows]
        output = args.output / 'candidate'
        assert run(generator_command(args.generator, inp, output, args.clone), 'emit')['exit'] == 0
        def execute(dest, label, optimize):
            source = args.output / (label + '.rs'); source.write_text(harness(dest, rows)); exe = args.output / (label + '.exe')
            assert run(['rustc', '--edition=2021', '--test', '--target=x86_64-pc-windows-gnu', '-C', 'opt-level=' + optimize, str(source), '-o', str(exe)], label + '-compile')['exit'] == 0
            return run(['wine', str(exe), '--nocapture'], label + '-execute')
        for level in ('0', '3'):
            result = execute(output, 'runtime' + level, level)
            assert result['exit'] == 0 and all(f'FLOAT_BODY_{i}_EXECUTED' in result['stdout'] for i in range(5))
        mutant = args.output / 'mutant'; shutil.copytree(output, mutant)
        target = next(r for r in rows if r['owner']['name'] == 'AddonExp')
        suffix = hashlib.sha256(target['member']['id'].encode()).hexdigest()[:10] + '_from_bytes'
        file = next(p for p in (mutant / 'rust/src/native').rglob('*.rs') if suffix in p.read_text())
        text = file.read_text(); start = text.index(suffix); pos = text.index(' / ', start)
        file.write_text(text[:pos] + ' * ' + text[pos + 3:])
        failed = execute(mutant, 'mutant', '0'); assert failed['exit'] == 101 and 'panicked' in failed['stderr']
        report['bodyMutationDetected'] = True; report['rejectedMutations'] = []
        for mutation in ('checked', 'wrapping', 'cycle', 'extra', 'offset', 'hash', 'conversion'):
            changed = copy.deepcopy(small); body = next(b for b in changed['nativeHelperBodies'] if b['memberId'] == target['member']['id'])
            operation = next(n for n in body['nodes'] if n['kind'] == 'binary-Divide')
            if mutation == 'checked': operation['checked'] = True
            if mutation == 'wrapping': operation['wrappingIntent'] = 'none'
            if mutation == 'cycle': operation['children'][0] = '0'
            if mutation == 'extra': body['nodes'].append(dict(operation, nodeId='unreachable'))
            if mutation == 'hash': body['bodySha256'] = '0' * 64
            if mutation == 'conversion': next(n for n in body['nodes'] if n['kind'] == 'conversion')['type'] = 'double'
            if mutation == 'offset': next(m for m in changed['members'] if m['id'] == target['fields'][0]['id'])['fieldOffsetVerified'] = False
            path = args.output / (mutation + '.json'); path.write_text(json.dumps(changed)); dest = args.output / mutation
            assert run(generator_command(args.generator, path, dest, args.clone), 'negative-' + mutation)['exit'] == 0
            row = next(m for m in json.loads((dest / 'coverage.json').read_text())['members'] if m['id'] == target['member']['id'])
            assert row['status'] == 'rejected', row
            report['rejectedMutations'].append(mutation)
        report['outputHashes'] = {str(p.relative_to(args.output)): digest(p) for p in args.output.rglob('*') if p.is_file() and p.suffix in ('.rs', '.exe')}
        report['passed'] = True
    finally:
        (args.output / 'summary.json').write_text(json.dumps(report, indent=2))
    print(json.dumps({'passed': report['passed'], 'members': report['members']}, indent=2))


if __name__ == '__main__':
    main()
