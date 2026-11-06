#!/usr/bin/env python3
"""Execute genuine implicit value-constructor byte initializers and negative controls."""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import re
import shutil

from verify_source_aliases import generator_command, run_command, sha_file


def harness(output):
    coverage = json.loads((output / 'coverage.json').read_text())
    rows = [m for m in coverage['members'] if m['reason'] == 'source-implicit-default-constructor']
    assert len(rows) == 4
    native = output / 'rust/src/native'
    code = ['#![allow(dead_code, unused_imports)]', 'mod native {']
    code += [f'#[path = "{p.resolve()}"] pub mod {p.parent.name};' for p in sorted(native.glob('*/mod.rs')) if p.parent.name != 'support']
    code.append('}')
    for i, row in enumerate(rows):
        method = 'default_initialize_' + hashlib.sha256(row['id'].encode()).hexdigest()[:10] + '_bytes'
        file = next(p for p in native.rglob('*.rs') if method in p.read_text())
        text = file.read_text(); start = text.index(method)
        size = int(re.search(r'get_mut\(\.\.(\d+)\)', text[start:])[1])
        call = row['rustPath'] + '::' + method
        code.append(f'''#[test] fn initializer_{i}() {{
            let mut bytes = vec![0xa5u8; {size + 1}];
            assert_eq!({call}(&mut bytes), Some(()));
            assert!(bytes[..{size}].iter().all(|b| *b == 0));
            assert_eq!(bytes[{size}], 0xa5);
            let mut short = vec![0xa5u8; {size - 1}];
            assert_eq!({call}(&mut short), None);
            assert!(short.iter().all(|b| *b == 0xa5));
            assert_eq!({call}(&mut []), None);
            println!("INITIALIZER_{i}_EXECUTED");
        }}''')
    return '\n'.join(code)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('ir', 'clone', 'generator', 'output'):
        parser.add_argument('--' + name, type=Path, required=True)
    args = parser.parse_args(); args.output.mkdir(parents=True, exist_ok=False)
    report = {'passed': False, 'commands': [], 'hashes': {str(p): sha_file(p) for p in (args.ir, args.generator, Path(__file__))}}
    def run(cmd, label):
        result = run_command(cmd, Path.cwd(), args.output / label, 180); report['commands'].append(result)
        return result
    def emit(inp, dest, verify=True):
        cmd = generator_command(args.generator, inp, dest, args.clone)
        if verify:
            cmd += ['--verify-default-constructors', str(args.clone)]
        assert run(cmd, dest.name + '-emit')['exit'] == 0
    def execute(dest, label):
        source = args.output / (label + '.rs'); source.write_text(harness(dest)); exe = args.output / (label + '.exe')
        assert run(['rustc', '--edition=2021', '--test', '--target=x86_64-pc-windows-gnu', str(source), '-o', str(exe)], label + '-compile')['exit'] == 0
        return run(['wine', str(exe), '--nocapture'], label + '-execute')
    try:
        output = args.output / 'candidate'; emit(args.ir, output)
        result = execute(output, 'runtime')
        assert result['exit'] == 0 and all(f'INITIALIZER_{i}_EXECUTED' in result['stdout'] for i in range(4))
        mutant = args.output / 'mutant'; shutil.copytree(output, mutant)
        files = [p for p in (mutant / 'rust/src/native').rglob('*.rs') if '.fill(0)' in p.read_text()]
        assert files
        for p in files:
            p.write_text(p.read_text().replace('.fill(0)', '.fill(1)'))
        failed = execute(mutant, 'mutant'); assert failed['exit'] == 101
        report['bodyMutationDetected'] = True
        original = json.loads(args.ir.read_text())
        ctor = next(m for m in original['members'] if m['methodKind'] == 'Constructor')
        report['rejectedMutations'] = []
        for mutation in ('no-proof', 'body', 'line', 'size', 'forged-proof'):
            changed = copy.deepcopy(original)
            m = next(m for m in changed['members'] if m['id'] == ctor['id'])
            if mutation == 'body': m['bodySha256'] = 'a' * 64
            if mutation == 'line': m['sourceLine'] += 1
            if mutation == 'size':
                owner = next(t for t in changed['types'] if t['id'] == m['containingTypeId'])
                if owner['kind'] == 'enum':
                    owner['enumUnderlyingType'] = 'decimal'
                else:
                    owner['effectiveSize'] = None
            if mutation == 'forged-proof': changed['verifiedDefaultConstructors'] = [ctor['id']]
            path = args.output / (mutation + '.json'); path.write_text(json.dumps(changed)); dest = args.output / mutation
            emit(path, dest, mutation not in ('no-proof', 'forged-proof'))
            row = next(m for m in json.loads((dest / 'coverage.json').read_text())['members'] if m['id'] == ctor['id'])
            assert row['status'] == 'rejected', row
            report['rejectedMutations'].append(mutation)
        report['outputHashes'] = {str(p.relative_to(args.output)): sha_file(p) for p in args.output.rglob('*') if p.is_file() and p.suffix in ('.rs', '.exe')}
        report['passed'] = True
    finally:
        (args.output / 'summary.json').write_text(json.dumps(report, indent=2))
    print(json.dumps({'passed': report['passed'], 'mutations': report['rejectedMutations']}))


if __name__ == '__main__':
    main()
