#!/usr/bin/env python3
"""Compare generated copied-value math with cached FFXIVClientStructs originals."""
import argparse
import copy
import hashlib
import json
import os
from pathlib import Path
import random
import shutil
import struct

from verify_source_aliases import run_command, sha_file


def bits(value):
    return struct.unpack('<I', struct.pack('<f', value))[0]


def samples(count, case, argument):
    if case in (40, 41): return [0x80000000 if (case + argument) % 2 else 0] * count
    special = [0, 0x3f800000, 0x80000000, 0x7fc00000, 0x7f800000, 1, 0x80000001, 0xff800000]
    if case < len(special): return [special[case]] * count
    if case < 16:
        edge = special + [0x7f7fffff, 0xff7fffff, 0x00800000, 0x80800000, 0x7fa00001, 0xbf800000, 0x3f000000, 0xc0000000]
        return [edge[(case + argument + i) % len(edge)] for i in range(count)]
    rng = random.Random(case * 1009 + argument * 73)
    return [bits(rng.randint(-32, 32) / 8) for _ in range(count)]


def leaves(shape, shapes, offset=0):
    result = []
    for field in shape['fields']:
        if field.get('type', 'float') == 'float': result.append(dict(field, offset=offset + field['offset']))
        else: result.extend(leaves(shapes[field['type']], shapes, offset + field['offset']))
    return result


def requests(ir, report, coverage):
    members = {m['id']: m for m in ir['members']}; types = {t['id']: t for t in ir['types']}
    shapes = {t['display']: t for t in report['types']}
    emitted = {m['id']: m for m in coverage['members'] if m['reason'] == 'source-value-math-helper'}
    helpers = {h['id']: h for h in report['helpers']}
    result = []
    for id in sorted(emitted):
        m = members[id]; owner = types[m['containingTypeId']]; helper = helpers[id]
        receiver = not m['isStatic'] and m['methodKind'] != 'Constructor'
        parameter_types = [p['type'] for p in m['parameters']]
        rows = []
        for case in range(42):
            row = {'arguments': [samples(1 if p == 'float' else len(leaves(shapes[p], shapes)), case, i + 1) for i, p in enumerate(parameter_types)]}
            if receiver: row['receiver'] = samples(len(leaves(shapes[owner['signature']], shapes)), case, 0)
            rows.append(row)
        assert len(helper['arguments']) == len(parameter_types) + int(receiver)
        result.append({'id': id, 'owner': owner['signature'], 'kind': 'Constructor' if m['methodKind'] == 'Constructor' else m['kind'],
                       'name': m['name'], 'parameterTypes': parameter_types, 'cases': rows})
    assert result
    return {'types': report['types'], 'requests': result}


def harness(output, ir, report, request, answers):
    shapes = {t['display']: t for t in report['types']}; helpers = {h['id']: h for h in report['helpers']}
    members = {m['id']: m for m in ir['members']}; coverage = {m['id']: m for m in json.loads((output / 'coverage.json').read_text())['members']}
    answers = {a['id']: a['cases'] for a in answers}
    native = output / 'rust/src/native'
    code = ['#![allow(dead_code, unused_imports, unused_variables, unused_parens)]', 'mod native {']
    code += [f'#[path="{p.resolve()}"] pub mod {p.parent.name};' for p in sorted(native.glob('*/mod.rs')) if p.parent.name != 'support']
    code += ['}', 'fn same(actual: f32, want: u32) { if f32::from_bits(want).is_nan() { assert!(actual.is_nan()); } else { assert_eq!(actual.to_bits(), want); } }']
    for index, row in enumerate(request['requests']):
        m = members[row['id']]; helper = helpers[m['id']]; call = coverage[m['id']]['rustPath'] + '::' + helper['name']
        receiver = 'receiver' in row['cases'][0]
        input_types = ([row['owner']] if receiver else []) + row['parameterTypes']
        result_type = row['owner'] if row['kind'] == 'Constructor' else m['type']
        table = []
        for case, answer in zip(row['cases'], answers[m['id']]):
            inputs = ([case['receiver']] if receiver else []) + case['arguments']
            literals = ['[' + ','.join(f'{b}u32' for b in values) + ']' for values in inputs]
            literals.append(str(answer['boolean']).lower() if result_type == 'bool' else '[' + ','.join(f'{b}u32' for b in answer['bits']) + ']')
            table.append('(' + ','.join(literals) + ',)')
        code.append(f'#[test] fn original_{index}() {{')
        names = [f'in{i}' for i in range(len(input_types))]
        code.append('for (' + ','.join(names + ['want']) + ',) in [' + ','.join(table) + '] {')
        arguments = []
        for i, typ in enumerate(input_types):
            if typ == 'float': arguments.append(f'f32::from_bits(in{i}[0])'); continue
            shape = shapes[typ]; code.append(f'let mut bytes{i} = [0xa5u8; {shape["size"]}];')
            for j, field in enumerate(leaves(shape, shapes)):
                o = field['offset']; code.append(f'bytes{i}[{o}..{o+4}].copy_from_slice(&in{i}[{j}].to_le_bytes());')
            code.append(f'let before{i} = bytes{i};'); arguments.append(f'&bytes{i}')
        code.append(f'let actual = {call}(' + ','.join(arguments) + ').unwrap();')
        if result_type == 'bool': code.append('assert_eq!(actual, want);')
        elif result_type == 'float': code.append('same(actual, want[0]);')
        else:
            for i, field in enumerate(leaves(shapes[result_type], shapes)):
                o = field['offset']; code.append(f'same(f32::from_le_bytes(actual[{o}..{o+4}].try_into().unwrap()), want[{i}]);')
        for i, typ in enumerate(input_types):
            if typ != 'float': code.append(f'assert_eq!(bytes{i}, before{i});')
        code.append('}')
        # Each copied record argument must have its entire declared extent.
        for short, typ in enumerate(input_types):
            if typ == 'float': continue
            arguments = ['0.0f32' if t == 'float' else f'&[0u8; {shapes[t]["size"] - int(i == short)}]' for i, t in enumerate(input_types)]
            code.append(f'assert!({call}(' + ','.join(arguments) + ').is_none());')
        code.append(f'println!("ORIGINAL_{index}_EXECUTED"); }}')
    return '\n'.join(code)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('ir', 'clone', 'generator', 'reference', 'output'): parser.add_argument('--' + name, type=Path, required=True)
    args = parser.parse_args(); args.output.mkdir(parents=True, exist_ok=False)
    report = {'passed': False, 'commands': [], 'hashes': {str(p): sha_file(p) for p in (args.ir, args.generator, args.reference, Path(__file__), Path(__file__).with_name('ValueMathOracle.cs'))}}
    def run(command, label, timeout=300):
        result = run_command(command, Path.cwd(), args.output / label, timeout); report['commands'].append(result); return result
    def emit(ir, destination):
        result = run(['dotnet', str(args.generator), '--ir', str(ir), '--emit', '--emit-no-ir-copy', '--skip-rust-check', '--verify-value-math', str(args.clone), '--value-math-reference', str(args.reference), '--output', str(destination)], destination.name + '-emit')
        assert result['exit'] == 0, result['stderr']
    try:
        candidate = args.output / 'candidate'; emit(args.ir, candidate)
        ir = json.loads(args.ir.read_text()); plans = json.loads((candidate / 'value-math.json').read_text()); cov = json.loads((candidate / 'coverage.json').read_text())
        request = requests(ir, plans, cov); inp = args.output / 'requests.json'; inp.write_text(json.dumps(request))
        # Reuse the current installed compiler and runtime metadata. No restore.
        sdk = run(['dotnet', '--version'], 'sdk'); assert sdk['exit'] == 0
        root = Path('/usr/share/dotnet'); csc = root / 'sdk' / sdk['stdout'].strip() / 'Roslyn/bincore/csc.dll'
        references = list(plans['references']); refs = args.output / 'oracle.rsp'
        oracle = args.output / 'ValueMathOracle.dll'
        refs.write_text('\n'.join(['-nologo', '-target:exe', '-nullable:enable', '-out:' + str(oracle)] + ['-r:' + p for p in references] + [str(Path(__file__).with_name('ValueMathOracle.cs').resolve())]))
        assert run(['dotnet', str(csc), '@' + str(refs)], 'oracle-compile')['exit'] == 0
        oracle.with_suffix('.runtimeconfig.json').write_text(json.dumps({'runtimeOptions': {'tfm': 'net10.0', 'framework': {'name': 'Microsoft.NETCore.App', 'version': '10.0.0'}}}))
        answers_path = args.output / 'answers.json'; original = run(['dotnet', str(oracle), str(args.reference), str(inp), str(answers_path)], 'originals')
        assert original['exit'] == 0 and f'VALUE_MATH_ORIGINALS_EXECUTED {len(request["requests"])}' in original['stdout'], original['stderr']
        answers = json.loads(answers_path.read_text())
        def execute(output, label):
            source = args.output / (label + '.rs'); source.write_text(harness(output, ir, plans, request, answers)); exe = args.output / (label + '.exe')
            result = run(['rustc', '--edition=2021', '--test', '--target=x86_64-pc-windows-gnu', str(source), '-o', str(exe)], label + '-compile')
            assert result['exit'] == 0, result['stderr']
            return run(['wine', str(exe), '--nocapture'], label + '-execute')
        result = execute(candidate, 'runtime'); assert result['exit'] == 0 and all(f'ORIGINAL_{i}_EXECUTED' in result['stdout'] for i in range(len(request['requests']))), result['stdout'] + result['stderr']
        mutant = args.output / 'mutant'; shutil.copytree(candidate, mutant); changed = 0
        for p in (mutant / 'rust/src/native').rglob('*.rs'):
            text = p.read_text()
            if ': f32 = (' in text and ' * ' in text:
                p.write_text(text.replace(' * ', ' + ')); changed += 1
        assert changed > 0
        failed = execute(mutant, 'mutant'); assert failed['exit'] == 101
        report['arithmeticMutationDetected'] = True; report['rejectedMutations'] = []
        target = next(m for m in ir['members'] if '.Vector3.Dot(' in m['id'] and m['origin'] == 'source')
        for mutation in ('body-hash', 'offset', 'parameter-type', 'parameter-ref', 'source-line', 'method-kind', 'return-shape'):
            changed = copy.deepcopy(ir); member = next(m for m in changed['members'] if m['id'] == target['id'])
            if mutation == 'body-hash': member['bodySha256'] = '0' * 64
            if mutation == 'offset':
                field = next(m for m in changed['members'] if m['containingTypeId'] == member['containingTypeId'] and m['name'] == 'X' and m['kind'] == 'Field'); field['fieldOffset'] = 4
            if mutation == 'parameter-type': member['parameters'][0]['type'] = 'float'
            if mutation == 'parameter-ref': member['parameters'][0]['refKind'] = 'Ref'
            if mutation == 'source-line': member['sourceLine'] += 1
            if mutation == 'method-kind': member['methodKind'] = 'Conversion'
            if mutation == 'return-shape': member['typeShape'] = 'pointer'
            path = args.output / (mutation + '.json'); path.write_text(json.dumps(changed)); dest = args.output / mutation; emit(path, dest)
            row = next(m for m in json.loads((dest / 'coverage.json').read_text())['members'] if m['id'] == target['id']); assert row['status'] == 'rejected', row
            report['rejectedMutations'].append(mutation)
        nested = next((m for m in ir['members'] if '.AxisAlignedBounds.get_Center~' in m['id']), None)
        if nested is not None:
            for mutation in ('nested-offset', 'nested-type', 'nested-extent', 'child-witness'):
                changed = copy.deepcopy(ir)
                field = next(m for m in changed['members'] if m['containingTypeId'] == nested['containingTypeId'] and m['name'] == 'Min')
                if mutation == 'nested-offset': field['fieldOffset'] = 4
                if mutation == 'nested-type': field['type'] = field['typeShape'] = 'global::FFXIVClientStructs.FFXIV.Common.Math.Vector4'
                if mutation == 'nested-extent': next(t for t in changed['types'] if t['id'] == nested['containingTypeId'])['effectiveSize'] = 16
                if mutation == 'child-witness': next(m for m in changed['members'] if m['id'] == 'F:FFXIVClientStructs.FFXIV.Common.Math.Vector3.X')['fieldOffsetVerified'] = False
                path = args.output / (mutation + '.json'); path.write_text(json.dumps(changed)); dest = args.output / mutation; emit(path, dest)
                rejected = json.loads((dest / 'coverage.json').read_text())['members']
                ids = {nested['id'], 'P:' + nested['containingTypeId'][2:] + '.Center'}
                assert all(m['status'] == 'rejected' for m in rejected if m['id'] in ids)
                report['rejectedMutations'].append(mutation)
        report.update(passed=True, members=[r['id'] for r in request['requests']], casesPerMember=42, floatingContract='Exact non-NaN component bits, including both mixed signed-zero orders; NaN payloads unspecified; output padding is not source ABI evidence')
        report['outputHashes'] = {str(p.relative_to(args.output)): sha_file(p) for p in args.output.rglob('*') if p.is_file() and p.suffix in ('.rs', '.exe', '.dll')}
    finally:
        (args.output / 'summary.json').write_text(json.dumps(report, indent=2))
    print(json.dumps({'passed': report['passed'], 'executedRows': len(report['members']), 'casesPerMember': report['casesPerMember']}))


if __name__ == '__main__': main()
