#!/usr/bin/env python3
"""Source-bound scalar methods, constants and generated-bitfield consumers."""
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


# Expectations are read from source expressions, not evaluated from semantic IR.
CASES = {
    ('Group', 'get_AllianceGroupIndexCount'): ('!IsAlliance ? 0 : IsSmallGroupAlliance ? 6 : 3', ['AllianceFlags']),
    ('HouseId', 'get_IsWorkshop'): ('RoomNumber == 0x3FF', ['Data2']),
    ('MJIMinionSlot', 'IsSlotPopulated'): ('MinionId != 0', ['MinionId']),
    ('MobHunt', 'IsMarkBillObtained'): ('(ObtainedFlags & 1 << index) != 0', ['ObtainedFlags']),
    ('PublicInstance', 'IsInstancedArea'): ('InstanceId != 0', ['InstanceId']),
    ('Material', 'AdjustSamplerFlags'): ('(samplerFlags & 0xFFFFFDFFu) | 0x1C0', []),
    ('Utf8String', 'get_HasDefault'): ('true', []),
    ('Utf8String', 'get_IsCopyable'): ('true', []),
    ('Utf8String', 'get_IsDisposable'): ('true', []),
    ('Utf8String', 'get_IsMovable'): ('true', []),
    ('AddonNamePlate', 'get_NumNamePlateObjects'): ('50', []),
    ('AgentFieldMarker', 'IsFieldMarkerActive'): ('(ActiveMarkerFlags & (1 << index)) != 0', ['ActiveMarkerFlags']),
    ('FieldMarkerPreset', 'IsMarkerActive'): ('(ActiveMarkers & 1 << index) != 0', ['ActiveMarkers']),
    ('TofuUnpackedObject', 'get_Angle'): ('(short)(IsNegativeAngle ? -AngleRaw : AngleRaw)', ['BitField0', 'AngleRaw'])
}
BITS = {
    'IsAlliance': ('AllianceFlags', 'bool', 0, 1),
    'IsSmallGroupAlliance': ('AllianceFlags', 'bool', 1, 1),
    'RoomNumber': ('Data2', 'short', 6, 10),
    'IsNegativeAngle': ('BitField0', 'bool', 15, 1)
}


def expected(key, values, argument):
    owner, name = key
    x = values[0] if values else 0
    if owner == 'Group': return 0 if x & 1 == 0 else 6 if x & 2 else 3
    if owner == 'HouseId': return x >> 6 == 1023
    if owner == 'TofuUnpackedObject': return -values[1] if x & 32768 else values[1]
    if owner == 'Material': return (argument & 0xfffffdff) | 0x1c0
    if owner == 'Utf8String': return True
    if owner == 'AddonNamePlate': return 50
    if name in ('IsSlotPopulated', 'IsInstancedArea'): return x != 0
    return (x & (1 << (argument & 31))) != 0


def collect(ir, clone):
    members = {m['id']: m for m in ir['members']}; types = {t['id']: t for t in ir['types']}
    rows = []; selected = {}
    for body in ir['nativeHelperBodies']:
        m = members[body['memberId']]; owner = types[m['containingTypeId']]; key = (owner['name'], m['name'])
        if key not in CASES or m['origin'] != 'source': continue
        path = clone / m['sourcePath']; line = m['sourceLine']
        # A method symbol may point to the declaration preceding its arrow body.
        lines = path.read_text().splitlines()
        arrow = next(i for i in range(line - 1, min(line + 3, len(lines))) if '=>' in lines[i])
        expression = body_text(path, arrow + 1)
        assert expression.strip() == '=> ' + CASES[key][0], (key, expression)
        prefix = lines[arrow].split('=>', 1)[0]
        if not prefix.strip(): expression = prefix + expression
        assert digest(path) == m['sourceSha256'] == owner['sourceSha256']
        assert hashlib.sha256(expression.encode()).hexdigest() == m['bodySha256'] == body['bodySha256']
        fields = [next(f for f in ir['members'] if f['containingTypeId'] == owner['id'] and f['kind'] == 'Field' and f['name'] == name) for name in CASES[key][1]]
        for f in fields:
            assert f['sourceSha256'] == digest(path) and f['sourcePath'] == m['sourcePath']
            assert source_field_declaration(path, f['sourceLine'], f['name'], f['type']) == f['fieldOffset']
        for node in body['nodes']:
            if node['kind'] != 'property-read': continue
            getter = members[node['methodId']]; name = getter['name'][4:]; field, typ, shift, width = BITS[name]
            assert getter['origin'] == 'generated' and getter['containingTypeId'] == owner['id']
            length = r'(?:,\s*1)?' if typ == 'bool' and width == 1 else r',\s*' + str(width)
            assert re.search(r'\[BitField<' + typ + r'>\(nameof\(' + name + r'\),\s*' + str(shift) + length + r'\)\]', path.read_text()), name
            assert any(f['name'] == field for f in fields)
            selected[getter['id']] = {'member': getter, 'owner': owner}
        row = dict(member=m, owner=owner, body=body, key=key, fields=fields)
        rows.append(row); selected[m['id']] = row
        prop = next((p for p in ir['members'] if p['kind'] == 'Property' and p['containingTypeId'] == owner['id'] and p['name'] == m['name'][4:]), None) if m['kind'] == 'Accessor' else None
        if prop:
            selected[prop['id']] = dict(member=prop, owner=owner)
            rows.append(dict(row, member=prop))
    assert len(rows) == 22, len(rows)
    return rows, sliced(ir, list(selected.values()))


def harness(output, rows):
    native = output / 'rust/src/native'; coverage = {m['id']: m for m in json.loads((output / 'coverage.json').read_text())['members']}
    code = ['#![allow(dead_code, unused_variables, unused_imports, unused_parens)]', 'mod native {']
    code += [f'#[path = "{p.resolve()}"] pub mod {p.parent.name};' for p in sorted(native.glob('*/mod.rs')) if p.parent.name != 'support']
    code.append('}')
    for i, row in enumerate(rows):
        m = row['member']; cov = coverage[m['id']]; assert cov['status'] == 'emitted', cov
        suffix = hashlib.sha256(m['id'].encode()).hexdigest()[:10] + '_from_bytes'
        methods = [match[1] for p in native.rglob('*.rs') for match in re.finditer(r'pub fn (\w+_' + suffix + r')\(', p.read_text())]
        assert len(methods) == 1; call = cov['rustPath'] + '::' + methods[0]
        fields = row['fields']; domains = []
        for f in fields:
            rust, size, _ = PRIMITIVES[f['type']]; bits = size * 8
            if f['name'] == 'Data2': values = range(65536)
            elif f['name'] == 'BitField0': values = [0, 32767, 32768, 65535]
            elif bits == 8: values = range(256)
            else: values = [0, 1, 2, 255, 256, (1 << (bits - int(rust.startswith('i')))) - 1] + ([-1, -(1 << (bits - 1))] if rust.startswith('i') else [1 << (bits - 1)])
            domains.append(values)
        arguments = [None]
        if m['parameters']:
            arguments = ([0, 1, 0x200, 0xffffffff, 0xaaaaaaaa, 0x55555555] + [1 << b for b in range(32)]) if m['parameters'][0]['type'] == 'uint' else [-2147483648, -65, -64, -33, -32, -1, *range(66), 2147483647]
        result = 'bool' if m['type'] == 'bool' else PRIMITIVES[m['type']][0]
        extent = max((f['fieldOffset'] + PRIMITIVES[f['type']][1] for f in fields), default=0)
        entries = []
        for values, arg in itertools.product(itertools.product(*domains), arguments):
            literals = [f'{v}{PRIMITIVES[f["type"]][0]}' for f, v in zip(fields, values)]
            if arg is not None: literals.append(f'{arg}{PRIMITIVES[m["parameters"][0]["type"]][0]}')
            want = expected(row['key'], values, arg)
            literals.append(str(want).lower() if result == 'bool' else f'{want}{result}')
            entries.append('(' + ','.join(literals) + ',)')
        names = [f'v{j}' for j in range(len(fields))] + (['argument'] if m['parameters'] else []) + ['want']
        code.append(f'#[test] fn scalar_{i}() {{ let mut bytes = vec![0xa5u8; {extent + 1}];')
        code.append('for (' + ','.join(names) + ',) in [' + ','.join(entries) + '] {')
        for j, f in enumerate(fields):
            offset = f['fieldOffset']; end = offset + PRIMITIVES[f['type']][1]
            code.append(f'bytes[{offset}..{end}].copy_from_slice(&v{j}.to_le_bytes());')
        arg = ', argument' if m['parameters'] else ''
        code.append(f'let before = bytes.clone(); assert_eq!({call}(&bytes{arg}), Some(want)); assert_eq!(bytes, before); }}')
        argument = ', 0' if m['parameters'] else ''
        if fields: code.append(f'assert_eq!({call}(&bytes[..{extent - 1}]{argument}), None);')
        else:
            want = expected(row['key'], [], 0); literal = str(want).lower() if result == 'bool' else f'{want}{result}'
            code.append(f'assert_eq!({call}(&[]{argument}), Some({literal}));')
        code.append(f'println!("SCALAR_{i}_EXECUTED"); }}')
    return '\n'.join(code)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('ir', 'clone', 'generator', 'output'): parser.add_argument('--' + name, type=Path, required=True)
    args = parser.parse_args(); args.output.mkdir(parents=True, exist_ok=False)
    report = {'passed': False, 'commands': [], 'hashes': {str(p): digest(p) for p in (args.ir, args.generator, Path(__file__))}}
    def run(cmd, label):
        result = run_command(cmd, Path.cwd(), args.output / label, 300); report['commands'].append(result); return result
    def emit(path, dest):
        assert run(generator_command(args.generator, path, dest, args.clone), dest.name + '-emit')['exit'] == 0
    try:
        ir = json.loads(args.ir.read_text()); rows, small = collect(ir, args.clone)
        commit = run_command(['git', 'rev-parse', 'HEAD'], args.clone, args.output / 'clone-commit', 30)
        report['commands'].append(commit); assert commit['exit'] == 0 and commit['stdout'].strip() == ir['cloneCommit']
        path = args.output / 'slice.json'; path.write_text(json.dumps(small)); output = args.output / 'candidate'; emit(path, output)
        def execute(dest, label):
            source = args.output / (label + '.rs'); source.write_text(harness(dest, rows)); exe = args.output / (label + '.exe')
            assert run(['rustc', '--edition=2021', '--test', '--target=x86_64-pc-windows-gnu', str(source), '-o', str(exe)], label + '-compile')['exit'] == 0
            return run(['wine', str(exe), '--nocapture'], label + '-execute')
        result = execute(output, 'runtime'); assert result['exit'] == 0 and all(f'SCALAR_{i}_EXECUTED' in result['stdout'] for i in range(len(rows)))
        mutant = args.output / 'mutant'; shutil.copytree(output, mutant); count = 0
        for p in (mutant / 'rust/src/native').rglob('*.rs'):
            text = p.read_text()
            if '.wrapping_shl(' in text: p.write_text(text.replace('.wrapping_shl(', '.wrapping_shr(')); count += 1
        assert count > 0; failed = execute(mutant, 'mutant'); assert failed['exit'] == 101
        report['shiftMutationDetected'] = True
        bit_mutant = args.output / 'bit-mutant'; shutil.copytree(output, bit_mutant); count = 0
        for p in (bit_mutant / 'rust/src/native').rglob('*.rs'):
            text = p.read_text()
            if '1023u64' in text: p.write_text(text.replace('1023u64', '511u64')); count += 1
        assert count > 0; failed = execute(bit_mutant, 'bit-mutant'); assert failed['exit'] == 101
        report['bitfieldMutationDetected'] = True; report['rejectedMutations'] = []
        target = next(r['member'] for r in rows if r['key'][0] == 'HouseId' and r['member']['kind'] == 'Accessor')
        for mutation in ('property-target', 'duplicate-attribute', 'width', 'offset', 'hash', 'extra-node'):
            changed = copy.deepcopy(small); body = next(b for b in changed['nativeHelperBodies'] if b['memberId'] == target['id'])
            field = next(m for m in changed['members'] if m['name'] == 'Data2' and m['containingTypeId'] == target['containingTypeId'])
            if mutation == 'property-target': next(n for n in body['nodes'] if n['kind'] == 'property-read')['methodId'] = 'M:Foreign.Getter'
            if mutation == 'duplicate-attribute': field['attributes'] += [a for a in field['attributes'] if '"RoomNumber"' in a]
            if mutation == 'width': field['attributes'] = [a.replace(', 6, 10)', ', 6, 11)') for a in field['attributes']]
            if mutation == 'offset': field['fieldOffsetVerified'] = False
            if mutation == 'hash': body['bodySha256'] = '0' * 64
            if mutation == 'extra-node': body['nodes'].append(dict(body['nodes'][-1], nodeId='unreachable'))
            inp = args.output / (mutation + '.json'); inp.write_text(json.dumps(changed)); dest = args.output / mutation; emit(inp, dest)
            cov = json.loads((dest / 'coverage.json').read_text()); ids = {target['id'], 'P:' + target['containingTypeId'][2:] + '.IsWorkshop'}
            assert all(m['status'] == 'rejected' for m in cov['members'] if m['id'] in ids)
            report['rejectedMutations'].append(mutation)
        method = next(r['member'] for r in rows if r['key'][0] == 'MobHunt')
        for mutation in ('checked-shift', 'shift-wrapping', 'parameter-name', 'parameter-shape', 'by-ref', 'static-receiver'):
            changed = copy.deepcopy(small)
            member = next(m for m in changed['members'] if m['id'] == method['id'])
            body = next(b for b in changed['nativeHelperBodies'] if b['memberId'] == method['id'])
            shift = next(n for n in body['nodes'] if n['kind'] == 'binary-LeftShift')
            if mutation == 'checked-shift': shift['checked'] = True
            if mutation == 'shift-wrapping': shift['wrappingIntent'] = 'none'
            if mutation == 'parameter-name': next(n for n in body['nodes'] if n['kind'] == 'parameter')['fieldId'] = 'foreign'
            if mutation == 'parameter-shape': member['parameters'][0]['typeShape'] = 'pointer'
            if mutation == 'by-ref': member['parameters'][0]['refKind'] = 'Ref'
            if mutation == 'static-receiver': member['isStatic'] = True
            inp = args.output / (mutation + '.json'); inp.write_text(json.dumps(changed)); dest = args.output / mutation; emit(inp, dest)
            cov = json.loads((dest / 'coverage.json').read_text())
            assert next(m for m in cov['members'] if m['id'] == method['id'])['status'] == 'rejected'
            report['rejectedMutations'].append(mutation)
        report['members'] = [r['member']['id'] for r in rows]
        report['outputHashes'] = {str(p.relative_to(args.output)): digest(p) for p in args.output.rglob('*') if p.is_file() and p.suffix in ('.rs', '.exe')}
        report['passed'] = True
    finally:
        (args.output / 'summary.json').write_text(json.dumps(report, indent=2))
    print(json.dumps({'passed': report['passed'], 'executedRows': len(report['members'])}))


if __name__ == '__main__': main()
