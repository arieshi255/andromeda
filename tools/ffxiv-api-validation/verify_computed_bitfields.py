#!/usr/bin/env python3
"""Execute computed packed-bit getter/setter pairs from retained source IR."""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import re
import shutil

from verify_bitfield_accessors import ATTR
from verify_source_aliases import body_text, generator_command, run_command, sha_file, source_field_declaration, PRIMITIVES


def cases(ir, clone):
    members = {m['id']: m for m in ir['members']}
    rows = []
    for body in ir['nativeHelperBodies']:
        m = members[body['memberId']]
        if m['origin'] != 'source' or m['methodKind'] not in ('PropertyGet', 'PropertySet'):
            continue
        path = clone / m['sourcePath']; expression = body_text(path, m['sourceLine'])
        if m['methodKind'] == 'PropertyGet':
            match = re.fullmatch(r'=> \(byte\)\((\w+) \+ 1\)', expression.strip())
        else:
            match = re.fullmatch(r'=> (\w+) = \(byte\)\(value - 1\)', expression.strip())
        if not match:
            continue
        assert sha_file(path) == m['sourceSha256']
        assert hashlib.sha256(expression.encode()).hexdigest() == m['bodySha256'] == body['bodySha256']
        fields = [(f, a) for f in ir['members'] if f['containingTypeId'] == m['containingTypeId'] and f['kind'] == 'Field'
                  for text in f['attributes'] if (a := ATTR.search(text)) and a[2] == match[1]]
        assert len(fields) == 1
        f, attr = fields[0]
        assert f['sourceSha256'] == sha_file(path) and f['sourcePath'] == m['sourcePath']
        assert source_field_declaration(path, f['sourceLine'], f['name'], f['type']) == f['fieldOffset']
        assert re.search(r'\[BitField<byte>\(nameof\(' + match[1] + r'\),\s*' + attr[3] + r',\s*' + attr[4] + r'\)\]', path.read_text())
        rows.append((m, f, int(attr[3]), int(attr[4])))
    assert len(rows) == 30
    return rows


def harness(output, rows):
    native = output / 'rust/src/native'; cov = {m['id']: m for m in json.loads((output / 'coverage.json').read_text())['members']}
    code = ['#![allow(dead_code, unused_imports, unused_parens)]', 'mod native {']
    code += [f'#[path = "{p.resolve()}"] pub mod {p.parent.name};' for p in sorted(native.glob('*/mod.rs')) if p.parent.name != 'support']
    code.append('}')
    for i, (m, f, shift, width) in enumerate(rows):
        setter = m['methodKind'] == 'PropertySet'; row = cov[m['id']]
        reason = 'source-property-projection' if m['kind'] == 'Property' else 'exact-source-integer-setter' if setter else 'exact-source-integer-getter'
        assert row['status'] == 'emitted' and row['reason'] == reason, row
        suffix = hashlib.sha256(m['id'].encode()).hexdigest()[:10]
        methods = [match[1] for p in native.rglob('*.rs') for match in re.finditer(r'pub fn (\w+_' + suffix + r'_(?:from_bytes|in_bytes))\(', p.read_text())]
        methods = [name for name in methods if name.endswith('_in_bytes' if setter else '_from_bytes')]
        assert len(methods) == 1
        call = row['rustPath'] + '::' + methods[0]; offset = f['fieldOffset']; size = PRIMITIVES[f['type']][1]; end = offset + size
        mask = (1 << width) - 1; storage_mask = (1 << (size * 8)) - 1
        table = []
        for old in [0, storage_mask, 0xaaaaaaaa & storage_mask, 0x55555555 & storage_mask]:
            for value in range(256):
                if setter:
                    expected = ((old & ~(mask << shift)) | ((((value - 1) & 255) & mask) << shift)) & storage_mask
                    table.append(f'({old}u64,{value}u8,{expected}u64)')
                else:
                    old_value = (old & ~(mask << shift)) | ((value & mask) << shift)
                    expected = (((old_value >> shift) & mask) + 1) & 255
                    table.append(f'({old_value}u64,{value}u8,{expected}u64)')
        code.append(f'#[test] fn computed_{i}() {{ let mut bytes = vec![0xa5u8; {end + 1}];')
        code.append('for (old, value, expected) in [' + ','.join(table) + '] {')
        code.append(f'bytes[{offset}..{end}].copy_from_slice(&old.to_le_bytes()[..{size}]);')
        if setter:
            code.append(f'assert_eq!({call}(&mut bytes, value), Some(())); assert_eq!(&bytes[{offset}..{end}], &expected.to_le_bytes()[..{size}]);')
        else:
            code.append(f'let _ = value; assert_eq!({call}(&bytes), Some(expected as u8));')
        code.append(f'assert!(bytes[..{offset}].iter().all(|b| *b == 0xa5)); assert_eq!(bytes[{end}], 0xa5); }}')
        if setter:
            code.append(f'let mut short = vec![0xa5u8; {end - 1}]; assert_eq!({call}(&mut short, 0), None); assert!(short.iter().all(|b| *b == 0xa5));')
        else:
            code.append(f'assert_eq!({call}(&bytes[..{end - 1}]), None);')
        code.append(f'println!("COMPUTED_{i}_EXECUTED"); }}')
    return '\n'.join(code)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('ir', 'clone', 'generator', 'output'):
        parser.add_argument('--' + name, type=Path, required=True)
    parser.add_argument('--properties', action='store_true', help='Also execute complete property getter/setter projections')
    args = parser.parse_args(); args.output.mkdir(parents=True, exist_ok=False)
    report = {'passed': False, 'commands': [], 'hashes': {str(p): sha_file(p) for p in (args.ir, args.generator, Path(__file__))}}
    def run(cmd, label):
        result = run_command(cmd, Path.cwd(), args.output / label, 180); report['commands'].append(result); return result
    def emit(path, dest):
        assert run(generator_command(args.generator, path, dest, args.clone), dest.name + '-emit')['exit'] == 0
    try:
        ir = json.loads(args.ir.read_text()); rows = cases(ir, args.clone)
        if args.properties:
            projections = []
            for m, field, shift, width in rows:
                prop = next(p for p in ir['members'] if p['kind'] == 'Property' and p['containingTypeId'] == m['containingTypeId'] and p['name'] == m['name'][4:])
                assert prop['sourceSha256'] == m['sourceSha256'] and prop['sourcePath'] == m['sourcePath'] and prop['type'] == 'byte'
                projections.append((dict(prop, methodKind=m['methodKind']), field, shift, width))
            rows += projections
        output = args.output / 'candidate'; emit(args.ir, output)
        def execute(dest, label):
            source = args.output / (label + '.rs'); source.write_text(harness(dest, rows)); exe = args.output / (label + '.exe')
            assert run(['rustc', '--edition=2021', '--test', '--target=x86_64-pc-windows-gnu', str(source), '-o', str(exe)], label + '-compile')['exit'] == 0
            return run(['wine', str(exe), '--nocapture'], label + '-execute')
        result = execute(output, 'runtime'); assert result['exit'] == 0 and all(f'COMPUTED_{i}_EXECUTED' in result['stdout'] for i in range(len(rows)))
        mutant = args.output / 'mutant'; shutil.copytree(output, mutant); changed = 0
        for p in (mutant / 'rust/src/native').rglob('*.rs'):
            text = p.read_text()
            if '.wrapping_sub(' in text:
                p.write_text(text.replace('.wrapping_sub(', '.wrapping_add(')); changed += 1
        assert changed > 0
        failed = execute(mutant, 'mutant'); assert failed['exit'] == 101
        report['bodyMutationDetected'] = True; report['rejectedMutations'] = []
        target = next(m for m, _, _, _ in rows if m['methodKind'] == 'PropertySet')
        for mutation in ('checked', 'wrong-target', 'parameter', 'extra-node', 'cycle', 'hash'):
            modified = copy.deepcopy(ir); body = next(b for b in modified['nativeHelperBodies'] if b['memberId'] == target['id']); root = next(n for n in body['nodes'] if n['nodeId'] == '0')
            if mutation == 'checked': root['checked'] = True
            if mutation == 'wrong-target': root['methodId'] = 'M:Foreign.Setter'
            if mutation == 'parameter': next(n for n in body['nodes'] if n['kind'] == 'parameter')['fieldId'] = 'foreign'
            if mutation == 'extra-node': body['nodes'].append(dict(root, nodeId='unreachable'))
            if mutation == 'cycle': root['children'][1] = '0'
            if mutation == 'hash': body['bodySha256'] = '0' * 64
            path = args.output / (mutation + '.json'); path.write_text(json.dumps(modified)); dest = args.output / mutation; emit(path, dest)
            row = next(m for m in json.loads((dest / 'coverage.json').read_text())['members'] if m['id'] == target['id']); assert row['status'] == 'rejected', row
            if args.properties:
                prop_id = 'P:' + target['containingTypeId'][2:] + '.' + target['name'][4:]
                prop_row = next(m for m in json.loads((dest / 'coverage.json').read_text())['members'] if m['id'] == prop_id)
                assert prop_row['status'] == 'rejected', prop_row
            report['rejectedMutations'].append(mutation)
        report['members'] = [m['id'] for m, _, _, _ in rows]
        report['outputHashes'] = {str(p.relative_to(args.output)): sha_file(p) for p in args.output.rglob('*') if p.is_file() and p.suffix in ('.rs', '.exe')}
        report['passed'] = True
    finally:
        (args.output / 'summary.json').write_text(json.dumps(report, indent=2))
    print(json.dumps({'passed': report['passed'], 'members': len(report['members'])}))


if __name__ == '__main__':
    main()
