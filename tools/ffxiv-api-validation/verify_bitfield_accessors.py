#!/usr/bin/env python3
"""Exercise source-declared packed-bit properties and accessor projections."""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import re
import shutil

from verify_source_aliases import generator_command, run_command, sha_file, source_field_declaration, PRIMITIVES

ATTR = re.compile(r'BitFieldAttribute<System\.(Boolean|Byte|UInt16|UInt32|UInt64)>\("(\w+)", (\d+), (\d+)\)')
TYPES = {'Boolean': 'bool', 'Byte': 'byte', 'UInt16': 'ushort', 'UInt32': 'uint', 'UInt64': 'ulong'}


def harness(output, ir, clone):
    native = output / 'rust/src/native'
    coverage = {m['id']: m for m in json.loads((output / 'coverage.json').read_text())['members']}
    rows = [m for m in ir['members'] if coverage.get(m['id'], {}).get('reason') == 'source-bitfield-accessor']
    assert len(rows) == 27, len(rows)
    code = ['#![allow(dead_code, unused_imports)]', 'mod native {']
    code += [f'#[path = "{p.resolve()}"] pub mod {p.parent.name};' for p in sorted(native.glob('*/mod.rs')) if p.parent.name != 'support']
    code.append('}')
    for i, m in enumerate(rows):
        name = m['name'] if m['kind'] == 'Property' else m['name'][4:]
        matches = [(f, a) for f in ir['members'] if f['kind'] == 'Field' for attr in f['attributes'] if (a := ATTR.search(attr)) and a[2] == name]
        assert len(matches) == 1
        f, a = matches[0]; typ = TYPES[a[1]]; shift, width = int(a[3]), int(a[4]); mask = (1 << width) - 1
        path = clone / m['sourcePath']; assert sha_file(path) == m['sourceSha256'] == f['sourceSha256']
        assert source_field_declaration(path, f['sourceLine'], f['name'], f['type']) == f['fieldOffset']
        assert re.search(r'\[BitField<' + typ + r'>\(nameof\(' + name + r'\),\s*' + str(shift) + r',\s*' + str(width) + r'\)\]', path.read_text())
        size = PRIMITIVES[f['type']][1]; offset = f['fieldOffset']; extent = offset + size; storage_mask = (1 << (size * 8)) - 1
        suffix = hashlib.sha256(m['id'].encode()).hexdigest()[:10]
        methods = [(p, match[1]) for p in native.rglob('*.rs') for match in re.finditer(r'pub fn (\w+_' + suffix + r'_(?:from_bytes|in_bytes))\(', p.read_text())]
        assert len(methods) == (2 if m['kind'] == 'Property' else 1)
        code.append(f'#[test] fn bitfield_{i}() {{ let mut bytes = vec![0xa5u8; {extent + 1}];')
        values = list(range(256)) if size == 1 else [0, 1, storage_mask, 0xaaaaaaaa & storage_mask] + [1 << b for b in range(size * 8)]
        for _, method in methods:
            call = coverage[m['id']]['rustPath'] + '::' + method
            setter = method.endswith('_in_bytes')
            rust = 'bool' if typ == 'bool' else PRIMITIVES[typ][0]
            type_mask = 1 if typ == 'bool' else (1 << (PRIMITIVES[typ][1] * 8)) - 1
            table = []
            for value in values:
                for incoming in ([0, 1] if typ == 'bool' else sorted({0, 1, type_mask, mask & type_mask, (mask + 1) & type_mask})) if setter else [0]:
                    expected = ((value & ~(mask << shift)) | ((incoming & mask) << shift)) & storage_mask if setter else (value >> shift) & mask & type_mask
                    table.append(f'({value}u64,{incoming}u64,{expected}u64)')
            code.append('for (old, incoming, expected) in [' + ','.join(table) + '] {')
            code.append(f'bytes[{offset}..{extent}].copy_from_slice(&old.to_le_bytes()[..{size}]);')
            if setter:
                value = 'incoming != 0' if typ == 'bool' else f'incoming as {rust}'
                code.append(f'assert_eq!({call}(&mut bytes, {value}), Some(())); assert_eq!(&bytes[{offset}..{extent}], &expected.to_le_bytes()[..{size}]);')
            else:
                expected = 'expected != 0' if typ == 'bool' else f'expected as {rust}'
                code.append(f'assert_eq!({call}(&bytes), Some({expected}));')
            code.append(f'assert_eq!(bytes[{extent}], 0xa5); }}')
            if setter:
                value = 'true' if typ == 'bool' else '1'
                code.append(f'let mut short = vec![0xa5u8; {extent - 1}]; assert_eq!({call}(&mut short, {value}), None); assert!(short.iter().all(|b| *b == 0xa5));')
            else:
                code.append(f'assert_eq!({call}(&bytes[..{extent - 1}]), None);')
        code.append(f'println!("BITFIELD_{i}_EXECUTED"); }}')
    return '\n'.join(code), len(rows)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('ir', 'clone', 'generator', 'output'):
        parser.add_argument('--' + name, type=Path, required=True)
    args = parser.parse_args(); args.output.mkdir(parents=True, exist_ok=False)
    ir = json.loads(args.ir.read_text())
    report = {'passed': False, 'commands': [], 'hashes': {str(p): sha_file(p) for p in (args.ir, args.generator, Path(__file__), args.clone / 'InteropGenerator.Runtime/BitOps.cs', args.clone / 'InteropGenerator/Generator/InteropGenerator.Rendering.cs')}}
    def run(cmd, label):
        result = run_command(cmd, Path.cwd(), args.output / label, 180); report['commands'].append(result); return result
    def emit(path, dest):
        assert run(generator_command(args.generator, path, dest, args.clone), dest.name + '-emit')['exit'] == 0
    def execute(dest, label):
        text, count = harness(dest, ir, args.clone); source = args.output / (label + '.rs'); source.write_text(text); exe = args.output / (label + '.exe')
        assert run(['rustc', '--edition=2021', '--test', '--target=x86_64-pc-windows-gnu', str(source), '-o', str(exe)], label + '-compile')['exit'] == 0
        return run(['wine', str(exe), '--nocapture'], label + '-execute'), count
    try:
        output = args.output / 'candidate'; emit(args.ir, output)
        result, count = execute(output, 'runtime'); assert result['exit'] == 0 and all(f'BITFIELD_{i}_EXECUTED' in result['stdout'] for i in range(count))
        report['executedRows'] = count
        mutant = args.output / 'mutant'; shutil.copytree(output, mutant)
        files = [p for p in (mutant / 'rust/src/native').rglob('*.rs') if 'let next = (old &' in p.read_text()]; assert files
        for p in files:
            p.write_text(p.read_text().replace('let next = (old &', 'let next = (old |'))
        failed, _ = execute(mutant, 'mutant'); assert failed['exit'] == 101; report['bodyMutationDetected'] = True
        report['rejectedMutations'] = []
        for mutation in ('offset', 'width', 'type', 'duplicate'):
            changed = copy.deepcopy(ir)
            for f in changed['members']:
                if f['kind'] != 'Field' or not any(ATTR.search(a) for a in f['attributes']): continue
                if mutation == 'offset': f['fieldOffsetVerified'] = False
                if mutation == 'type': f['type'] = 'float'
                if mutation == 'width': f['attributes'] = [re.sub(r', (\d+)\)$', ', 99)', a) if ATTR.search(a) else a for a in f['attributes']]
                if mutation == 'duplicate': f['attributes'] += [a for a in f['attributes'] if ATTR.search(a)]
            path = args.output / (mutation + '.json'); path.write_text(json.dumps(changed)); dest = args.output / mutation; emit(path, dest)
            assert not any(m['reason'] == 'source-bitfield-accessor' for m in json.loads((dest / 'coverage.json').read_text())['members'])
            report['rejectedMutations'].append(mutation)
        report['outputHashes'] = {str(p.relative_to(args.output)): sha_file(p) for p in args.output.rglob('*') if p.is_file() and p.suffix in ('.rs', '.exe')}
        report['passed'] = True
    finally:
        (args.output / 'summary.json').write_text(json.dumps(report, indent=2))
    print(json.dumps({'passed': report['passed'], 'executedRows': report['executedRows']}))


if __name__ == '__main__':
    main()
