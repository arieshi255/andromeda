#!/usr/bin/env python3
"""Execute a retained source view whose non-storage Span dependencies were rejected."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil

from verify_source_aliases import generator_command, run_command, sha_file, source_field_declaration


def harness(output):
    native = output / 'rust/src/native'
    code = ['#![allow(dead_code, unused_imports)]', 'mod native {']
    code += [f'#[path = "{p.resolve()}"] pub mod {p.parent.name};' for p in sorted(native.glob('*/mod.rs')) if p.parent.name != 'support']
    code += ['}', '''
#[test] fn genuine_source_view() {
    use native::client::layout_engine::group::SGDoorActionControllerView;
    let mut bytes = [0xa5u8; 497];
    for value in [i32::MIN, -1, 0, 1, i32::MAX] {
        bytes[44..48].copy_from_slice(&value.to_le_bytes());
        let view = SGDoorActionControllerView::new(&bytes).unwrap();
        assert_eq!(view.door_type(), Some(value));
        assert_eq!(view.as_bytes().len(), 496);
        assert_eq!(view._base_transforms().unwrap().len(), 4);
        assert_eq!(view._translations_array().unwrap().len(), 4);
        assert_eq!(view._rotations_array().unwrap().len(), 4);
        assert_eq!(view._door_objects().unwrap().len(), 4);
    }
    assert!(SGDoorActionControllerView::new(&bytes[..495]).is_none());
    println!("GENUINE_SOURCE_VIEW_EXECUTED");
}
''']
    return '\n'.join(code)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('ir', 'clone', 'generator', 'baseline-generator', 'output'):
        parser.add_argument('--' + name, type=Path, required=True)
    args = parser.parse_args(); args.output.mkdir(parents=True, exist_ok=False)
    report = {'passed': False, 'commands': [], 'hashes': {str(p): sha_file(p) for p in (args.ir, args.generator, args.baseline_generator, Path(__file__))}}
    def run(cmd, label):
        result = run_command(cmd, Path.cwd(), args.output / label, 180); report['commands'].append(result); return result
    try:
        ir = json.loads(args.ir.read_text()); field = next(m for m in ir['members'] if m['id'].endswith('SGDoorActionController.DoorType'))
        source = args.clone / field['sourcePath']; assert sha_file(source) == field['sourceSha256']
        assert source_field_declaration(source, field['sourceLine'], field['name'], field['type']) == field['fieldOffset'] == 44
        for label, generator in [('before', args.baseline_generator), ('after', args.generator)]:
            dest = args.output / label
            assert run(generator_command(generator, args.ir, dest, args.clone), label + '-emit')['exit'] == 0
            coverage = json.loads((dest / 'coverage.json').read_text())
            row = next(m for m in coverage['members'] if m['id'] == field['id'])
            assert row['status'] == ('rejected' if label == 'before' else 'emitted'), row
        def execute(dest, label):
            path = args.output / (label + '.rs'); path.write_text(harness(dest)); exe = args.output / (label + '.exe')
            assert run(['rustc', '--edition=2021', '--test', '--target=x86_64-pc-windows-gnu', str(path), '-o', str(exe)], label + '-compile')['exit'] == 0
            return run(['wine', str(exe), '--nocapture'], label + '-execute')
        result = execute(args.output / 'after', 'runtime'); assert result['exit'] == 0 and 'GENUINE_SOURCE_VIEW_EXECUTED' in result['stdout']
        mutant = args.output / 'mutant'; shutil.copytree(args.output / 'after', mutant)
        changed = 0
        for p in (mutant / 'rust/src/native').rglob('*.rs'):
            text = p.read_text()
            if 'get(44..44 + 4)' in text:
                p.write_text(text.replace('get(44..44 + 4)', 'get(45..45 + 4)')); changed += 1
        assert changed > 0
        failed = execute(mutant, 'mutant'); assert failed['exit'] == 101
        report['bodyMutationDetected'] = True
        # Malformed storage offsets must not be hidden by ignoring unrelated
        # helper-return dependency edges.
        target = next(m for m in ir['members'] if m['id'] == field['id']); target['fieldOffset'] = -1
        path = args.output / 'negative.json'; path.write_text(json.dumps(ir)); dest = args.output / 'negative'
        assert run(generator_command(args.generator, path, dest, args.clone), 'negative-emit')['exit'] == 0
        row = next(m for m in json.loads((dest / 'coverage.json').read_text())['members'] if m['id'] == field['id']); assert row['status'] == 'rejected'
        report['negativeOffsetRejected'] = True
        report['outputHashes'] = {str(p.relative_to(args.output)): sha_file(p) for p in args.output.rglob('*') if p.is_file() and p.suffix in ('.rs', '.exe')}
        report['passed'] = True
    finally:
        (args.output / 'summary.json').write_text(json.dumps(report, indent=2))
    print(json.dumps({'passed': report['passed']}))


if __name__ == '__main__':
    main()
